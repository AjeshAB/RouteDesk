//! Helpers for the role services.

use domain::{access::Actor, roles::Role, shared::DomainError};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{ServiceError, ServiceResult, shared::explain_constraint};

/// Loads a role and checks that the actor may change or remove it.
pub(super) async fn load_editable_role(
    conn: &mut PgConnection,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<Role> {
    let role = db::roles::find(conn, id)
        .await?
        .ok_or(DomainError::NotFound("The role"))?;
    if role.is_protected {
        return Err(DomainError::Forbidden(
            "The Admin role cannot be changed or removed.".to_owned(),
        )
        .into());
    }
    actor.require_can_grant(&role.permissions)?;
    Ok(role)
}

/// Explains a failed write when the role's name is in use.
pub(super) fn explain_name_taken(error: sqlx::Error) -> ServiceError {
    explain_constraint(
        error,
        "roles_name_unique",
        DomainError::field("name", "Another role already has this name."),
    )
}
