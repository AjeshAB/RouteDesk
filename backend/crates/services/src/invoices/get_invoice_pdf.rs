//! Downloading an invoice.

use domain::access::{Actor, catalogue::customer_invoices};
use uuid::Uuid;

use super::shared::load_invoice;
use crate::{AppContext, ServiceResult};

/// An invoice as a file.
pub struct InvoiceFile {
    /// Name to save it under.
    pub name: String,
    /// The PDF.
    pub content: Vec<u8>,
}

/// Draws an invoice as a PDF. It is made from the copy of names and rates inside
/// the invoice, so it is the same every time.
pub async fn get_invoice_pdf(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<InvoiceFile> {
    actor.require(customer_invoices::VIEW)?;
    let invoice = {
        let mut conn = ctx.pool.acquire().await?;
        load_invoice(&mut conn, actor, id).await?
    };
    let number = invoice.invoice.number.as_deref().unwrap_or("draft");
    Ok(InvoiceFile {
        // Numbers hold slashes, which file names cannot.
        name: format!("{}.pdf", number.replace('/', "-")),
        content: documents::invoice_pdf(&invoice)?,
    })
}
