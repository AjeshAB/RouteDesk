//! Helpers for the team services.

use domain::{
    access::{Actor, Portal, catalogue::teams},
    shared::DomainError,
    teams::{Team, TeamInput},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{ServiceError, ServiceResult, shared::explain_constraint, users::require_can_manage};

/// Loads a team or fails.
pub(super) async fn load_team(conn: &mut PgConnection, id: Uuid) -> ServiceResult<Team> {
    let team = db::teams::find(conn, id).await?;
    Ok(team.ok_or(DomainError::NotFound("The team"))?)
}

/// Checks the roles that a team is going to give.
///
/// Whoever joins gets them, so the actor must be allowed to give them. Admin is
/// left out on purpose: it should be given to one person at a time.
pub(super) async fn require_roles_fit(
    conn: &mut PgConnection,
    actor: &Actor,
    input: &TeamInput,
) -> ServiceResult<()> {
    for (field, role_id) in [
        ("lead_role_id", input.lead_role_id),
        ("employee_role_id", input.employee_role_id),
    ] {
        let Some(role_id) = role_id else { continue };
        let role = db::roles::find(conn, role_id)
            .await?
            .ok_or_else(|| DomainError::field(field, "This role no longer exists."))?;
        if role.is_protected || role.portal != Portal::Operations {
            return Err(DomainError::field(
                field,
                "A team can give any operations role except Admin.",
            )
            .into());
        }
        require_can_manage(actor, &[role])?;
    }
    Ok(())
}

/// Checks that the actor may say whether somebody is away: everyone for
/// themselves, and whoever manages the people of teams for others.
pub(super) fn require_absence_access(actor: &Actor, user_id: Uuid) -> Result<(), DomainError> {
    actor.require_staff()?;
    if actor.user_id == user_id {
        return Ok(());
    }
    actor.require(teams::MANAGE_MEMBERS)
}

/// Explains a failed write when the team's name is in use.
pub(super) fn explain_name_taken(error: sqlx::Error) -> ServiceError {
    explain_constraint(
        error,
        "teams_name_unique",
        DomainError::field("name", "Another team already has this name."),
    )
}
