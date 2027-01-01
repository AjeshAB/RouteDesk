//! Helpers for the services of billing profiles.

use domain::{
    access::Actor,
    fields::RecordKind,
    projects::{BillingProfile, BillingProfileInput},
    shared::DomainError,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    ServiceError, ServiceResult,
    projects::load_project,
    shared::{explain_constraint, load_fields},
};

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

/// Keeps exactly one default billing profile in a project: the first one, until
/// another one takes over.
pub(super) async fn settle_default(
    conn: &mut PgConnection,
    project_id: Uuid,
    id: Uuid,
    input: &mut BillingProfileInput,
) -> ServiceResult<()> {
    let has_other = db::billing_profiles::list(conn, project_id)
        .await?
        .iter()
        .any(|profile| profile.id != id && profile.rules.is_default);
    if !has_other {
        input.rules.is_default = true;
    } else if input.rules.is_default {
        db::billing_profiles::clear_default(conn, project_id).await?;
    }
    Ok(())
}

/// Explains a failed write when the chosen seller is gone.
pub(super) fn explain_seller_gone(error: sqlx::Error) -> ServiceError {
    explain_constraint(
        error,
        "billing_profiles_seller_fkey",
        DomainError::field("seller_id", "Choose one of your companies."),
    )
}

/// Cleans and checks input, including the format of the tax number.
pub(super) async fn check_input(
    conn: &mut PgConnection,
    input: BillingProfileInput,
) -> ServiceResult<BillingProfileInput> {
    let country = db::countries::find(conn, &input.country_code).await?;
    let fields = load_fields(conn, RecordKind::BillingProfile).await?;
    let input = input.checked(country.as_ref(), &fields)?;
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
