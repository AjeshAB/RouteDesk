//! The `number_series` table.

use domain::invoices::InvoiceKind;
use sqlx::PgConnection;
use uuid::Uuid;

/// Takes the next number of a series.
///
/// Others who need a number of the same series wait until this transaction ends.
/// If it fails, the number was never taken, so there are no gaps.
pub async fn take_next(
    conn: &mut PgConnection,
    seller_id: Uuid,
    kind: InvoiceKind,
    fiscal_year: &str,
) -> sqlx::Result<i32> {
    sqlx::query_scalar!(
        "INSERT INTO number_series (seller_id, kind, fiscal_year, last_number)
         VALUES ($1, $2, $3, 1)
         ON CONFLICT (seller_id, kind, fiscal_year)
         DO UPDATE SET last_number = number_series.last_number + 1
         RETURNING last_number",
        seller_id,
        kind.as_str(),
        fiscal_year
    )
    .fetch_one(conn)
    .await
}
