//! Changing a user's details, roles or active status.

use domain::{
    access::{Actor, catalogue::users},
    change_log::{ChangeAction, ChangeEntry, Changes, EntityType},
    shared::DomainError,
    users::{User, UserInput},
};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    access_rules::{
        load_picked_roles, require_can_manage, require_can_manage_user, require_projects_fit,
    },
    create_user::{explain_failed_write, project_names},
};
use crate::{AppContext, ServiceResult};

/// Stores changed details. Deactivating a user logs out all their devices.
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
    let new_roles = load_picked_roles(&mut tx, input).await?;
    if id == actor.user_id {
        require_own_access_unchanged(&before, input)?;
    }
    require_can_manage_user(&mut tx, actor, id).await?;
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
    if !input.is_active {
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
fn require_own_access_unchanged(before: &User, input: &UserInput) -> Result<(), DomainError> {
    let mut current: Vec<Uuid> = before.roles.iter().map(|role| role.id).collect();
    current.sort_unstable();
    if !input.is_active || current != input.role_ids {
        return Err(DomainError::Forbidden(
            "You cannot change your own roles or deactivate yourself. Ask another administrator."
                .to_owned(),
        ));
    }
    Ok(())
}

/// Names of a user's roles, for the change log.
fn role_names(user: &User) -> Vec<&str> {
    user.roles.iter().map(|role| role.name.as_str()).collect()
}

/// Writes the differences to the change log, if there are any.
async fn record_changes(
    conn: &mut PgConnection,
    actor: &Actor,
    before: &User,
    after: &User,
) -> ServiceResult<()> {
    let changes = Changes::default()
        .compare("email", &before.email, &after.email)
        .compare("full_name", &before.full_name, &after.full_name)
        .compare("is_active", &before.is_active, &after.is_active)
        .compare("roles", &role_names(before), &role_names(after))
        .compare("projects", &project_names(before), &project_names(after));
    if changes.is_empty() {
        return Ok(());
    }
    db::change_log::insert(
        conn,
        ChangeEntry {
            actor_id: Some(actor.user_id),
            entity_type: EntityType::User,
            entity_id: before.id,
            action: ChangeAction::Updated,
            changes,
        },
    )
    .await?;
    Ok(())
}
