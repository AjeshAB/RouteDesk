//! Changing a team.

use domain::{
    access::{Actor, catalogue::teams},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
    teams::{Team, TeamInput, TeamPosition},
};
use sqlx::PgConnection;
use uuid::Uuid;

use super::shared::{explain_name_taken, load_team, require_roles_fit};
use crate::{
    AppContext, ServiceResult,
    shared::record_change,
    users::{require_can_manage, require_can_manage_user},
};

/// Changes a team. Its people have the access of a newly chosen role from their
/// next request.
pub async fn update_team(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: TeamInput,
) -> ServiceResult<Team> {
    actor.require(teams::EDIT)?;
    let input = input.checked()?;
    let mut tx = ctx.pool.begin().await?;
    // The same lock as for changing users, so that nobody joins or loses their
    // last other role in between.
    db::roles::lock_admin_role(&mut tx).await?;
    let before = load_team(&mut tx, id).await?;
    if before.lead_role_id != input.lead_role_id
        || before.employee_role_id != input.employee_role_id
    {
        require_roles_fit(&mut tx, actor, &input).await?;
        require_can_change_roles(&mut tx, actor, &before, &input).await?;
    }
    if !input.is_active && before.member_count > 0 {
        return Err(DomainError::Conflict(
            "There are still people in this team. Move them to another team first.".to_owned(),
        )
        .into());
    }

    if before.is_active && !input.is_active {
        require_no_tickets(&mut tx, id).await?;
    }

    db::teams::update(&mut tx, id, &input)
        .await
        .map_err(explain_name_taken)?;
    let stranded = db::teams::members_without_role(&mut tx, id).await?;
    if !stranded.is_empty() {
        return Err(DomainError::Conflict(format!(
            "Without a role from this team, these people could not log in: {}. \
             Give them a role of their own first.",
            stranded.join(", ")
        ))
        .into());
    }
    let after = load_team(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Team, id),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&after)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}

/// Checks that no ticket waits for the team, now or in future.
async fn require_no_tickets(conn: &mut PgConnection, team_id: Uuid) -> ServiceResult<()> {
    let waiting = db::tickets::count_unresolved_of_team(conn, team_id).await?;
    if waiting > 0 {
        return Err(DomainError::Conflict(format!(
            "This team still has {waiting} tickets that are not done. Pass them to another \
             team first."
        ))
        .into());
    }
    let types = db::ticket_types::names_by_default_team(conn, team_id).await?;
    if !types.is_empty() {
        return Err(DomainError::Conflict(format!(
            "New tickets of these types go to this team: {}. Choose another team for them first.",
            types.join(", ")
        ))
        .into());
    }
    if db::ticket_settings::is_stage_team(conn, team_id).await? {
        return Err(DomainError::Conflict(
            "Tickets for new links go to this team at some step. Choose another team for it under \
             Ticket settings first."
                .to_owned(),
        )
        .into());
    }
    Ok(())
}

/// Checks that the actor may change the access of everyone in the team.
///
/// Choosing another role changes it for all of them at once, so the rules for
/// changing each person apply.
async fn require_can_change_roles(
    conn: &mut PgConnection,
    actor: &Actor,
    before: &Team,
    input: &TeamInput,
) -> ServiceResult<()> {
    let old_roles = db::roles::find_many(conn, &before.role_ids()).await?;
    require_can_manage(actor, &old_roles)?;
    for member in db::teams::list_members(conn, before.id).await? {
        let is_changed = match member.position {
            TeamPosition::Lead => before.lead_role_id != input.lead_role_id,
            TeamPosition::Employee => before.employee_role_id != input.employee_role_id,
        };
        if !is_changed {
            continue;
        }
        if member.user_id == actor.user_id && !actor.is_admin {
            return Err(DomainError::Forbidden(
                "This would change your own access. Ask another administrator.".to_owned(),
            )
            .into());
        }
        require_can_manage_user(conn, actor, member.user_id).await?;
    }
    Ok(())
}
