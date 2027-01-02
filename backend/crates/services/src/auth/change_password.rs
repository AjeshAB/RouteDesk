//! Changing one's own password.

use domain::{
    change_log::{ChangeAction, ChangeEntry, Changes, EntityType},
    shared::DomainError,
    users::validate_new_password,
};

use super::SignedIn;
use crate::{AppContext, ServiceResult, shared::passwords};

/// Replaces the signed-in person's password and logs out their other devices.
pub async fn change_password(
    ctx: &AppContext,
    current: &SignedIn,
    current_password: String,
    new_password: String,
) -> ServiceResult<()> {
    let user_id = current.user.id;
    validate_new_password(&new_password, &current.user.email)?;
    if new_password == current_password {
        return Err(DomainError::field(
            "new_password",
            "Choose a password that differs from the current one.",
        )
        .into());
    }

    let mut tx = ctx.pool.begin().await?;
    let credentials = db::users::lock_credentials(&mut tx, user_id)
        .await?
        .ok_or(DomainError::NotFound("The user"))?;
    if !passwords::verify(current_password, Some(credentials.password_hash)).await? {
        return Err(
            DomainError::field("current_password", "The current password is not correct.").into(),
        );
    }

    let hash = passwords::hash(new_password).await?;
    db::users::set_password(&mut tx, user_id, &hash, false).await?;
    db::sessions::revoke_for_user(&mut tx, user_id, Some(current.session_id)).await?;
    db::password_resets::cancel_for_user(&mut tx, user_id).await?;
    db::login_challenges::delete_for_user(&mut tx, user_id).await?;
    db::change_log::insert(
        &mut tx,
        ChangeEntry {
            actor_id: Some(user_id),
            rule_name: None,
            entity_type: EntityType::User,
            entity_id: user_id,
            action: ChangeAction::PasswordChanged,
            changes: Changes::default(),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
