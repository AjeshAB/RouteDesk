//! Reading an invoice.

use domain::{
    access::{Actor, catalogue::customer_invoices},
    invoices::InvoiceDetails,
};
use uuid::Uuid;

use super::shared::load_invoice;
use crate::{AppContext, ServiceResult};

/// Loads an invoice with its lines and payments. Customers do not get internal
/// notes on payments.
pub async fn get_invoice(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<InvoiceDetails> {
    actor.require(customer_invoices::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let mut invoice = load_invoice(&mut conn, actor, id).await?;
    if actor.is_customer() {
        for payment in &mut invoice.payments {
            payment.details.note = None;
        }
    }
    Ok(invoice)
}
