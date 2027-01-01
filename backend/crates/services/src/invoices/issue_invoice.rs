//! Approving a draft.

use domain::{
    access::{Actor, catalogue::customer_invoices},
    invoices::InvoiceDetails,
};
use uuid::Uuid;

use super::shared::{issue_draft, load_invoice, load_invoice_locked};
use crate::{AppContext, ServiceResult};

/// Issues a draft: it gets a number, and can only be corrected by a credit note
/// from then on.
pub async fn issue_invoice(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<InvoiceDetails> {
    actor.require(customer_invoices::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let draft = load_invoice_locked(&mut tx, actor, id).await?;
    issue_draft(&mut tx, Some(actor), &draft).await?;
    let issued = load_invoice(&mut tx, actor, id).await?;
    tx.commit().await?;
    Ok(issued)
}
