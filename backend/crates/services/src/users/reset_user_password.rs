//! Giving a user a new temporary password.

use common::security::generate_temporary_password;
use domain::{
    access::{Actor, catalogue::users},
    change_log::{ChangeAction, ChangeEntry, Changes, EntityType},
    shared::DomainError,
};
use uuid::Uuid;

use super::access_rules::require_can_manage_user;
use crate::{AppContext, ServiceError, ServiceResult, shared::passwords};

/// Replaces a user's password, logs out their devices and returns the temporary
/// password to pass on. It has to be replaced at the next login.
pub async fn reset_user_password(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<String> {
    actor.require(users::RESET_PASSWORD)?;
    if id == actor.user_id {
        return Err(DomainError::Forbidden(
            "Use \"Change password\" for your own account.".to_owned(),
        )
        .into());
    }

    let mut tx = ctx.pool.begin().await?;
    db::users::lock_credentials(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The user"))?;
    require_can_manage_user(&mut tx, actor, id).await?;

    let temporary_password = generate_temporary_password().map_err(ServiceError::random)?;
    let hash = passwords::hash(temporary_password.clone()).await?;
    db::users::set_password(&mut tx, id, &hash, true).await?;
    db::password_resets::cancel_for_user(&mut tx, id).await?;
    db::sessions::revoke_for_user(&mut tx, id, None).await?;
    db::login_challenges::delete_for_user(&mut tx, id).await?;
    db::change_log::insert(
        &mut tx,
        ChangeEntry {
            actor_id: Some(actor.user_id),
            rule_name: None,
            entity_type: EntityType::User,
            entity_id: id,
            action: ChangeAction::PasswordChanged,
            changes: Changes::default(),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(temporary_password)
}
