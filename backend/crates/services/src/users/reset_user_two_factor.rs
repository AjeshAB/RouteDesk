//! Removing a user's two-step sign-in, such as after a lost phone.

use domain::{
    access::{Actor, catalogue::users},
    change_log::ChangeAction,
    shared::DomainError,
};
use uuid::Uuid;

use super::access_rules::require_can_manage_user;
use crate::{AppContext, ServiceResult, two_factor::shared::record};

/// Removes the user's authenticator secret and backup codes, and logs out their
/// devices.
///
/// They log in with their password alone afterwards. If a role of theirs needs
/// two-step sign-in, they have to set it up again straight after.
pub async fn reset_user_two_factor(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require(users::RESET_TWO_FACTOR)?;
    if id == actor.user_id {
        return Err(DomainError::Forbidden(
            "Use \"Two-step sign-in\" in your account menu for your own account.".to_owned(),
        )
        .into());
    }

    let mut tx = ctx.pool.begin().await?;
    db::users::lock_credentials(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The user"))?;
    require_can_manage_user(&mut tx, actor, id).await?;

    if !db::user_two_factor::delete(&mut tx, id).await? {
        return Err(
            DomainError::Conflict("This user does not use two-step sign-in.".to_owned()).into(),
        );
    }
    db::failed_two_factor_codes::clear(&mut tx, id).await?;
    db::login_challenges::delete_for_user(&mut tx, id).await?;
    db::sessions::revoke_for_user(&mut tx, id, None).await?;
    record(&mut tx, actor.user_id, id, ChangeAction::TwoFactorReset).await?;
    tx.commit().await?;
    Ok(())
}
