//! Helpers for the role set services.

use domain::{
    roles::{RoleSet, RoleSetInput},
    shared::DomainError,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{ServiceError, ServiceResult, shared::explain_constraint};

/// Loads a role set or fails.
pub(super) async fn load_role_set(conn: &mut PgConnection, id: Uuid) -> ServiceResult<RoleSet> {
    let set = db::role_sets::find(conn, id).await?;
    Ok(set.ok_or(DomainError::NotFound("The role set"))?)
}

/// Checks that the roles exist and could be given to one person.
pub(super) async fn require_roles_fit(
    conn: &mut PgConnection,
    input: &RoleSetInput,
) -> ServiceResult<()> {
    let roles = db::roles::find_many(conn, &input.role_ids).await?;
    if roles.len() != input.role_ids.len() {
        return Err(DomainError::field("role_ids", "A chosen role no longer exists.").into());
    }
    if roles
        .windows(2)
        .any(|pair| pair[0].portal != pair[1].portal)
    {
        return Err(DomainError::field(
            "role_ids",
            "Customer and operations roles cannot be combined.",
        )
        .into());
    }
    Ok(())
}

/// Explains a failed write when the set's name is in use.
pub(super) fn explain_name_taken(error: sqlx::Error) -> ServiceError {
    explain_constraint(
        error,
        "role_sets_name_unique",
        DomainError::field("name", "Another role set already has this name."),
    )
}
