//! Changing a user's details, roles or active status.

use domain::{
    access::{Actor, catalogue::users},
    change_log::{ChangeAction, ChangeEntry, Changes, EntityType},
    roles::Role,
    shared::DomainError,
    users::{User, UserInput},
};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    access_rules::{load_picked_roles, require_can_manage, require_can_manage_user},
    create_user::email_taken,
};
use crate::{AppContext, ServiceResult, shared::explain_constraint};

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

    db::users::update(&mut tx, id, input)
        .await
        .map_err(|error| explain_constraint(error, "users_email_unique", email_taken()))?;
    if db::users::count_active_admins(&mut tx).await? == 0 {
        return Err(DomainError::Conflict(
            "This is the last active Admin. Make someone else an Admin first.".to_owned(),
        )
        .into());
    }
    if !input.is_active {
        db::sessions::revoke_for_user(&mut tx, id, None).await?;
    }
    record_changes(&mut tx, actor, &before, input, &new_roles).await?;

    let after = db::users::find(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The user"))?;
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

/// Writes the differences to the change log, if there are any.
async fn record_changes(
    conn: &mut PgConnection,
    actor: &Actor,
    before: &User,
    input: &UserInput,
    new_roles: &[Role],
) -> ServiceResult<()> {
    // Sorted, because the two lists come from queries that order them differently.
    let mut old_names: Vec<&str> = before.roles.iter().map(|role| role.name.as_str()).collect();
    let mut new_names: Vec<&str> = new_roles.iter().map(|role| role.name.as_str()).collect();
    old_names.sort_unstable();
    new_names.sort_unstable();

    let changes = Changes::default()
        .compare("email", &before.email, &input.email)
        .compare("full_name", &before.full_name, &input.full_name)
        .compare("is_active", &before.is_active, &input.is_active)
        .compare("roles", &old_names, &new_names);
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
