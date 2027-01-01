//! Rules about changing who is in a team.

use domain::{
    access::{Actor, Portal, catalogue::teams},
    shared::DomainError,
    teams::Team,
    users::User,
};
use sqlx::PgConnection;
use uuid::Uuid;

use super::shared::load_team;
use crate::{ServiceResult, users::require_can_manage_user};

/// Loads a team and a person, and checks that the actor may change whether and
/// as what that person is in the team.
pub(super) async fn load_for_member_change(
    conn: &mut PgConnection,
    actor: &Actor,
    team_id: Uuid,
    user_id: Uuid,
) -> ServiceResult<(Team, User)> {
    actor.require(teams::MANAGE_MEMBERS)?;
    // The same lock as for changing users, so that two changes at once cannot
    // leave somebody without any role.
    db::roles::lock_admin_role(conn).await?;
    let team = load_team(conn, team_id).await?;
    let user = db::users::find(conn, user_id)
        .await?
        .ok_or(DomainError::NotFound("The user"))?;
    if user_id == actor.user_id && !actor.is_admin {
        return Err(DomainError::Forbidden(
            "You cannot change your own teams. Ask another administrator.".to_owned(),
        )
        .into());
    }
    if user
        .roles
        .iter()
        .any(|role| role.portal != Portal::Operations)
    {
        return Err(DomainError::Conflict("Customers cannot be in a team.".to_owned()).into());
    }
    require_can_manage_user(conn, actor, user_id).await?;
    Ok((team, user))
}
