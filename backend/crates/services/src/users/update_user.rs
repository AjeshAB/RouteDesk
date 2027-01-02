//! Changing a user's details, roles, teams or active status.

use domain::{
    access::{Actor, catalogue::users},
    change_log::{ChangeAction, ChangeEntry, Changes, EntityType},
    shared::DomainError,
    teams::TeamPlace,
    users::{User, UserInput},
};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    access_rules::{
        load_picked_access, require_can_manage, require_can_manage_user, require_projects_fit,
    },
    create_user::{explain_failed_write, project_names, role_names, team_names},
};
use crate::{AppContext, ServiceResult, teams::record_team_changes};

/// Stores changed details. Deactivating a user logs out all their devices.
///
/// Whoever sets someone else's email could send that person's password reset
/// link to themselves, so doing that also needs the right to reset passwords.
/// A changed email ends the person's open reset links, and when someone else
/// changed it, their devices too, so a takeover cannot go unnoticed.
pub async fn update_user(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: &UserInput,
) -> ServiceResult<User> {
    actor.require(users::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    db::roles::lock_admin_role(&mut tx).await?;

    let before = db::users::find(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The user"))?;
    let new_roles = load_picked_access(&mut tx, input).await?;
    if id == actor.user_id {
        require_own_access_unchanged(actor, &before, input)?;
    }
    require_can_manage_user(&mut tx, actor, id).await?;
    let is_new_email = before.email != input.email;
    let is_someone_else = id != actor.user_id;
    if is_new_email && is_someone_else {
        actor.require(users::RESET_PASSWORD)?;
    }
    require_can_manage(actor, &new_roles)?;
    require_projects_fit(actor, input, &new_roles)?;

    db::users::update(&mut tx, id, input)
        .await
        .map_err(explain_failed_write)?;
    if db::users::count_active_admins(&mut tx).await? == 0 {
        return Err(DomainError::Conflict(
            "This is the last active Admin. Make someone else an Admin first.".to_owned(),
        )
        .into());
    }
    if is_new_email {
        db::password_resets::cancel_for_user(&mut tx, id).await?;
    }
    if !input.is_active || is_new_email && is_someone_else {
        db::sessions::revoke_for_user(&mut tx, id, None).await?;
    }
    let after = db::users::find(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The user"))?;
    record_changes(&mut tx, actor, &before, &after).await?;
    tx.commit().await?;
    Ok(after)
}

/// Stops people from locking themselves out by accident.
///
/// Admins may join and leave teams, because they can do everything anyway.
fn require_own_access_unchanged(
    actor: &Actor,
    before: &User,
    input: &UserInput,
) -> Result<(), DomainError> {
    let mut current: Vec<Uuid> = before.roles.iter().map(|role| role.id).collect();
    current.sort_unstable();
    let mut teams: Vec<TeamPlace> = before
        .teams
        .iter()
        .map(|team| TeamPlace {
            team_id: team.id,
            position: team.position,
        })
        .collect();
    teams.sort_unstable_by_key(|place| place.team_id);
    if !input.is_active || current != input.role_ids || !actor.is_admin && teams != input.teams {
        return Err(DomainError::Forbidden(
            "You cannot change your own roles or teams, or deactivate yourself. Ask another administrator."
                .to_owned(),
        ));
    }
    Ok(())
}

/// Writes the differences to the change log, if there are any.
async fn record_changes(
    conn: &mut PgConnection,
    actor: &Actor,
    before: &User,
    after: &User,
) -> ServiceResult<()> {
    record_team_changes(conn, Some(actor), Some(before), after).await?;
    let changes = Changes::default()
        .compare("email", &before.email, &after.email)
        .compare("full_name", &before.full_name, &after.full_name)
        .compare("is_active", &before.is_active, &after.is_active)
        .compare("roles", &role_names(before), &role_names(after))
        .compare("teams", &team_names(before), &team_names(after))
        .compare("projects", &project_names(before), &project_names(after));
    if changes.is_empty() {
        return Ok(());
    }
    db::change_log::insert(
        conn,
        ChangeEntry {
            actor_id: Some(actor.user_id),
            rule_name: None,
            entity_type: EntityType::User,
            entity_id: before.id,
            action: ChangeAction::Updated,
            changes,
        },
    )
    .await?;
    Ok(())
}
