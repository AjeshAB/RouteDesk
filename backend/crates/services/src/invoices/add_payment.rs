//! Recording money that arrived.

use domain::{
    access::{Actor, catalogue::customer_invoices},
    change_log::{ChangeAction, Changes, EntityType},
    invoices::{InvoiceDetails, InvoiceKind, PaymentInput},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::{load_invoice, load_invoice_locked};
use crate::{AppContext, ServiceResult, sellers::load_seller, shared::record_change};

/// Records a payment for an invoice. Returns the invoice with it.
pub async fn add_payment(
    ctx: &AppContext,
    actor: &Actor,
    invoice_id: Uuid,
    input: PaymentInput,
) -> ServiceResult<InvoiceDetails> {
    actor.require(customer_invoices::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let invoice = load_invoice_locked(&mut tx, actor, invoice_id).await?;
    if invoice.invoice.kind == InvoiceKind::CreditNote || invoice.invoice.number.is_none() {
        return Err(DomainError::Conflict("Only an issued invoice can be paid.".to_owned()).into());
    }
    let seller = load_seller(&mut tx, invoice.seller_id).await?;
    let country = db::countries::find(&mut tx, &seller.details.country_code)
        .await?
        .ok_or(DomainError::NotFound("The country"))?;
    let today = db::countries::today(&mut tx, &country).await?;
    let input = input.checked(invoice.invoice.open, today)?;
    db::payments::insert(&mut tx, Uuid::now_v7(), invoice_id, &input).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Invoice, invoice_id),
        ChangeAction::Updated,
        Changes::between(None, Some(&input)).labelled("Payment"),
    )
    .await?;
    let after = load_invoice(&mut tx, actor, invoice_id).await?;
    tx.commit().await?;
    Ok(after)
}
