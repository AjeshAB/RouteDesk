//! Helpers for the services of fields.

use domain::{fields::CustomField, shared::DomainError};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{ServiceError, ServiceResult, shared::explain_constraint};

/// Loads a field that an administrator added.
pub(super) async fn load_custom_field(
    conn: &mut PgConnection,
    id: Uuid,
) -> ServiceResult<CustomField> {
    let found = db::custom_fields::find(conn, id).await?;
    Ok(found.ok_or(DomainError::NotFound("The field"))?)
}

/// Explains a failed write when the name is in use.
pub(super) fn explain_label_taken(error: sqlx::Error) -> ServiceError {
    explain_constraint(
        error,
        "custom_fields_label_unique",
        DomainError::field("label", "You already have a field with this name."),
    )
}
