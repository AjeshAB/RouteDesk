//! Listing invoices.

use domain::{
    access::{Actor, catalogue::customer_invoices},
    invoices::{Invoice, InvoiceFilter},
    shared::{Page, PageRequest},
};

use crate::{AppContext, ServiceResult};

/// Lists invoices and credit notes, one page at a time. Customers only get issued
/// ones of their own projects.
pub async fn list_invoices(
    ctx: &AppContext,
    actor: &Actor,
    filter: InvoiceFilter,
    page: PageRequest,
) -> ServiceResult<Page<Invoice>> {
    actor.require(customer_invoices::VIEW)?;
    let filter = InvoiceFilter {
        visible_to: actor.limited_to(),
        ..filter
    };
    let mut conn = ctx.pool.acquire().await?;
    let (invoices, total) = db::invoices::list(&mut conn, &filter, page).await?;
    Ok(Page::new(invoices, total, page))
}
