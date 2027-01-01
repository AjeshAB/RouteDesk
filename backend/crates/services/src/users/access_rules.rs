//! Rules about which people and roles an administrator may handle.

use domain::{
    access::{Actor, PermissionSet, Portal, catalogue::projects},
    roles::Role,
    shared::DomainError,
    users::UserInput,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::ServiceResult;

/// Checks that the actor could have given all of these roles themselves.
///
/// Used both for roles being given and for the roles a person already holds:
/// resetting an Admin's password, for example, would be a way to become Admin.
pub(crate) fn require_can_manage(actor: &Actor, roles: &[Role]) -> Result<(), DomainError> {
    if roles.iter().any(|role| role.is_protected) {
        actor.require_admin()?;
    }
    let combined: PermissionSet = roles
        .iter()
        .flat_map(|role| role.permissions.iter())
        .collect();
    actor.require_can_grant(&combined)
}

/// Checks that the actor may manage an existing user, given the roles they hold.
pub(super) async fn require_can_manage_user(
    conn: &mut PgConnection,
    actor: &Actor,
    user_id: Uuid,
) -> ServiceResult<()> {
    let held = db::roles::list_for_user(conn, user_id).await?;
    Ok(require_can_manage(actor, &held)?)
}

/// Loads the roles picked for a user and checks that they fit together.
pub(super) async fn load_picked_roles(
    conn: &mut PgConnection,
    input: &UserInput,
) -> ServiceResult<Vec<Role>> {
    let roles = db::roles::find_many(conn, &input.role_ids).await?;
    if roles.len() != input.role_ids.len() {
        return Err(DomainError::field("role_ids", "A chosen role no longer exists.").into());
    }
    // One login opens one portal, so its roles must agree on which.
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
    Ok(roles)
}

/// Checks the projects picked for a user.
///
/// Only customers are limited to projects. Linking one gives access to it, so
/// whoever does that must be able to see projects themselves.
pub(super) fn require_projects_fit(
    actor: &Actor,
    input: &UserInput,
    roles: &[Role],
) -> Result<(), DomainError> {
    if input.project_ids.is_empty() {
        return Ok(());
    }
    actor.require(projects::VIEW)?;
    if roles.iter().any(|role| role.portal != Portal::Customer) {
        return Err(DomainError::field(
            "project_ids",
            "Only customers are linked to projects. Staff see all of them.",
        ));
    }
    Ok(())
}
