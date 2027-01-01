//! Loading an invoice.

use domain::{access::Actor, invoices::InvoiceDetails, shared::DomainError};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::ServiceResult;

/// Loads an invoice, if the person can see its project. Customers are told that
/// drafts do not exist.
pub(crate) async fn load_invoice(
    conn: &mut PgConnection,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<InvoiceDetails> {
    let found = db::invoices::find(conn, id, actor.limited_to()).await?;
    Ok(found.ok_or(DomainError::NotFound("The invoice"))?)
}

/// Loads an invoice and makes other changes to invoices of its project wait.
pub(crate) async fn load_invoice_locked(
    conn: &mut PgConnection,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<InvoiceDetails> {
    let project_id = load_invoice(conn, actor, id).await?.invoice.project_id;
    db::invoices::lock_project(conn, project_id).await?;
    // Loaded again, because it may have changed while this waited.
    load_invoice(conn, actor, id).await
}
