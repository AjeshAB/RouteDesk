//! Helpers for the services of billing profiles.

use domain::{
    access::Actor,
    projects::{BillingProfile, BillingProfileInput},
    shared::DomainError,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{ServiceResult, projects::load_project};

/// Loads a billing profile, if the person can see its project.
pub(super) async fn load_billing_profile(
    conn: &mut PgConnection,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<BillingProfile> {
    let profile = db::billing_profiles::find(conn, id)
        .await?
        .ok_or(DomainError::NotFound("The billing profile"))?;
    load_project(conn, actor, profile.project_id).await?;
    Ok(profile)
}

/// Cleans and checks input, including the format of the tax number.
pub(super) async fn check_input(
    conn: &mut PgConnection,
    input: BillingProfileInput,
) -> ServiceResult<BillingProfileInput> {
    let country = db::countries::find(conn, &input.country_code).await?;
    let input = input.checked(country.as_ref())?;
    if let (Some(country), Some(number)) = (&country, &input.tax_number)
        && !db::countries::tax_number_fits(conn, country, number).await?
    {
        return Err(DomainError::field(
            "tax_number",
            format!("This is not a valid {}.", country.tax_number_label),
        )
        .into());
    }
    Ok(input)
}
