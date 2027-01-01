//! Adding someone to a team, or changing what they are there.

use domain::{
    access::Actor,
    shared::DomainError,
    teams::{TeamMember, TeamPosition},
    users::User,
};
use uuid::Uuid;

use super::{member_rules::load_for_member_change, record_team_changes::record_membership};
use crate::{AppContext, ServiceResult, users::require_can_manage};

/// Makes a person a lead or an employee of a team. They get the role of that
/// position, and lose the one of their former position.
pub async fn set_team_member(
    ctx: &AppContext,
    actor: &Actor,
    team_id: Uuid,
    user_id: Uuid,
    position: TeamPosition,
) -> ServiceResult<Vec<TeamMember>> {
    let mut tx = ctx.pool.begin().await?;
    let (team, before) = load_for_member_change(&mut tx, actor, team_id, user_id).await?;
    if !team.is_active {
        return Err(DomainError::Conflict(
            "This team is switched off. Switch it on before adding people.".to_owned(),
        )
        .into());
    }
    if let Some(role_id) = team.role_of(position) {
        require_can_manage(actor, &db::roles::find_many(&mut tx, &[role_id]).await?)?;
    }
    db::teams::set_member(&mut tx, team_id, user_id, position).await?;
    require_has_role(&mut tx, &before).await?;
    record_membership(&mut tx, actor, &before).await?;
    let members = db::teams::list_members(&mut tx, team_id).await?;
    tx.commit().await?;
    Ok(members)
}

/// Checks that a change of teams leaves the person with a role, because without
/// one they could not open any page.
pub(super) async fn require_has_role(
    conn: &mut sqlx::PgConnection,
    user: &User,
) -> ServiceResult<()> {
    if db::roles::list_for_user(conn, user.id).await?.is_empty() {
        return Err(DomainError::Conflict(format!(
            "{} would be left without a role. Give them another team or a role of their own first.",
            user.full_name
        ))
        .into());
    }
    Ok(())
}
