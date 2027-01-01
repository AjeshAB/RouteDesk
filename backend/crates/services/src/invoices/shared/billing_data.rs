//! Collecting what invoices are made from.

use chrono::NaiveDate;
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

/// Which day it is for billing: that of our default company. Before one is
/// entered no invoice can be made, so any country will do for a preview.
pub(crate) async fn billing_today(
    conn: &mut PgConnection,
    data: &BillingData,
) -> ServiceResult<NaiveDate> {
    let home = data
        .sellers
        .iter()
        .find(|seller| seller.details.is_default)
        .map(|seller| &seller.details.country_code);
    let country = data
        .countries
        .iter()
        .find(|country| Some(&country.code) == home)
        .or(data.countries.first());
    Ok(match country {
        Some(country) => db::countries::today(conn, country).await?,
        None => chrono::Utc::now().date_naive(),
    })
}
