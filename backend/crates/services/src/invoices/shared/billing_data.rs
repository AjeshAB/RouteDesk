//! Collecting what invoices are made from.

use domain::invoices::BillingData;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::ServiceResult;

/// Loads everything that decides about the invoices of a project.
pub(crate) async fn load_billing_data(
    conn: &mut PgConnection,
    project_id: Uuid,
) -> ServiceResult<BillingData> {
    Ok(BillingData {
        charges: db::charges::list_billable(conn, project_id).await?,
        profiles: db::billing_profiles::list(conn, project_id).await?,
        sellers: db::sellers::list(conn).await?,
        categories: db::tax_categories::list(conn).await?,
        countries: db::countries::list(conn).await?,
    })
}
