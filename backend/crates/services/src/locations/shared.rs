//! Helpers for the services of locations.

use domain::{
    access::Actor,
    fields::RecordKind,
    lists::ListKey,
    locations::{Location, LocationInput},
    shared::DomainError,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    ServiceError, ServiceResult,
    shared::{load_choice, load_fields},
};

/// Loads a location, if the person can see its project. Others are told that it
/// does not exist.
pub(crate) async fn load_location(
    conn: &mut PgConnection,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<Location> {
    let found = db::locations::find(conn, id, actor.limited_to()).await?;
    Ok(found.ok_or(DomainError::NotFound("The location"))?)
}

/// Cleans and checks input, including its choices from lists.
pub(super) async fn check_input(
    conn: &mut PgConnection,
    input: LocationInput,
) -> ServiceResult<LocationInput> {
    let country = db::countries::find(conn, &input.country_code).await?;
    let fields = load_fields(conn, RecordKind::Location).await?;
    let input = input.checked(country.as_ref(), &fields)?;
    load_choice(conn, "type_id", ListKey::LocationType, input.type_id).await?;
    load_choice(conn, "product_id", ListKey::Product, input.product_id).await?;
    Ok(input)
}

/// Explains why the database refused to store a location.
pub(super) fn explain_failed_write(error: sqlx::Error) -> ServiceError {
    match db::violated_constraint(&error) {
        Some("locations_name_unique") => DomainError::field(
            "name",
            "Another location of this project already has this name.",
        )
        .into(),
        Some("locations_billing_profile_fkey") => DomainError::field(
            "billing_profile_id",
            "Choose a billing profile of this project.",
        )
        .into(),
        _ => error.into(),
    }
}
