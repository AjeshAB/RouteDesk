//! Choosing a new password with a reset link.

use common::security::hash_token;
use domain::{
    change_log::{ChangeAction, ChangeEntry, Changes, EntityType},
    shared::DomainError,
    users::validate_new_password,
};

use crate::{AppContext, ServiceResult, shared::passwords};

/// Uses up a reset link, sets the password and logs out every device.
pub async fn reset_password(
    ctx: &AppContext,
    token: &str,
    new_password: String,
) -> ServiceResult<()> {
    let mut tx = ctx.pool.begin().await?;
    let invalid_link = || {
        DomainError::Conflict("This link is no longer valid. Please ask for a new one.".to_owned())
    };

    // If a later step fails, the transaction is undone and the link still works.
    let user_id = db::password_resets::consume(&mut tx, &hash_token(token))
        .await?
        .ok_or_else(invalid_link)?;
    let user = db::users::lock_credentials(&mut tx, user_id)
        .await?
        .filter(|user| user.is_active)
        .ok_or_else(invalid_link)?;
    validate_new_password(&new_password, &user.email)?;

    let hash = passwords::hash(new_password).await?;
    db::users::set_password(&mut tx, user_id, &hash, false).await?;
    db::password_resets::cancel_for_user(&mut tx, user_id).await?;
    db::sessions::revoke_for_user(&mut tx, user_id, None).await?;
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
