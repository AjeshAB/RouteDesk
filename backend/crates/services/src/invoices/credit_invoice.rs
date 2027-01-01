//! Taking back an invoice or a part of it.

use domain::{
    access::{Actor, catalogue::customer_invoices},
    change_log::{ChangeAction, Changes, EntityType},
    invoices::{
        CreditInput, InvoiceDetails, InvoiceKind, NewInvoice, NewInvoiceLine, Numbering,
        credited_taxes,
    },
    shared::DomainError,
};
use sqlx::PgConnection;
use uuid::Uuid;

use super::shared::{load_invoice, load_invoice_locked, take_number};
use crate::{AppContext, ServiceResult, sellers::load_seller, shared::record_change};

/// Issues a credit note for an invoice. The invoice itself never changes.
pub async fn credit_invoice(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: CreditInput,
) -> ServiceResult<InvoiceDetails> {
    actor.require(customer_invoices::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let invoice = load_invoice_locked(&mut tx, actor, id).await?;
    if invoice.invoice.kind == InvoiceKind::CreditNote || invoice.invoice.number.is_none() {
        return Err(
            DomainError::Conflict("Only an issued invoice can be taken back.".to_owned()).into(),
        );
    }
    let input = input.checked(&invoice.lines)?;
    let lines = credit_lines(&mut tx, &invoice, &input).await?;

    let seller = load_seller(&mut tx, invoice.seller_id).await?;
    let country = db::countries::find(&mut tx, &seller.details.country_code)
        .await?
        .ok_or(DomainError::NotFound("The country"))?;
    let today = db::countries::today(&mut tx, &country).await?;
    let numbering = Numbering {
        number: take_number(&mut tx, &seller, &country, InvoiceKind::CreditNote, today).await?,
        issued_on: today,
        due_on: None,
    };
    let note = NewInvoice::credit_note(&invoice, numbering, input.reason, lines);
    let note_id = Uuid::now_v7();
    db::invoices::insert(&mut tx, note_id, &note).await?;
    let created = load_invoice(&mut tx, actor, note_id).await?;
    let after = load_invoice(&mut tx, actor, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Invoice, note_id),
        ChangeAction::Created,
        Changes::between(None, Some(&created.invoice)),
    )
    .await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Invoice, id),
        ChangeAction::Updated,
        Changes::between(Some(&invoice.invoice), Some(&after.invoice)),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}

/// Writes the lines of a credit note, and gives periods back if they are invoiced
/// again.
async fn credit_lines(
    conn: &mut PgConnection,
    invoice: &InvoiceDetails,
    input: &CreditInput,
) -> ServiceResult<Vec<NewInvoiceLine>> {
    let mut lines = Vec::new();
    for line in &invoice.lines {
        let Some(credit) = input.lines.iter().find(|credit| credit.line_id == line.id) else {
            continue;
        };
        let earlier = db::invoice_lines::credited_taxes(conn, line.id).await?;
        lines.push(NewInvoiceLine {
            charge_id: line.charge_id,
            corrects_id: Some(line.id),
            tax_category_id: line.tax_category_id,
            description: line.description.clone(),
            place: line.place.clone(),
            service_code: line.service_code.clone(),
            period_start: line.period_start,
            period_end: line.period_end,
            unit_price: credit.net,
            quantity_milli: 1000,
            discount_bp: 0,
            net: credit.net,
            holds_period: false,
            taxes: credited_taxes(line, credit.net, &earlier),
        });
        if input.bill_again {
            db::invoice_lines::release_period(conn, line.id).await?;
        }
    }
    Ok(lines)
}
