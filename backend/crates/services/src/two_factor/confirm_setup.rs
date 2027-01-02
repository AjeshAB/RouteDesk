//! Finishing the setup with a first code from the app.

use domain::{change_log::ChangeAction, shared::DomainError, two_factor::SignInCode};

use super::shared::{
    accept_code, forget_wrong_codes, issue_backup_codes, lock_key, record, refuse_code,
    require_not_blocked, require_own_password,
};
use crate::{AppContext, ServiceResult, auth::SignedIn};

/// Turns two-step sign-in on once the app's code is right, and returns the
/// first backup codes, which are shown only this once.
///
/// The person's other devices are logged out, because they logged in without a
/// code. This device stays logged in.
pub async fn confirm_setup(
    ctx: &AppContext,
    current: &SignedIn,
    typed_code: &str,
) -> ServiceResult<Vec<String>> {
    require_own_password(current)?;
    let code = SignInCode::App(SignInCode::parse_app_code(typed_code)?);
    let user = &current.user;

    let mut tx = ctx.pool.begin().await?;
    require_not_blocked(&mut tx, user.id).await?;
    let (key, is_enabled) = lock_key(ctx, &mut tx, user.id, &user.email)
        .await?
        .ok_or_else(|| {
            DomainError::Conflict("Start the setup again to get a new QR code.".to_owned())
        })?;
    if is_enabled {
        return Err(DomainError::Conflict("Two-step sign-in is on already.".to_owned()).into());
    }
    if accept_code(&mut tx, user.id, &key, &code).await?.is_none() {
        tx.rollback().await?;
        return Err(refuse_code(ctx, user.id).await);
    }

    db::user_two_factor::enable(&mut tx, user.id).await?;
    let backup_codes = issue_backup_codes(&mut tx, user.id).await?;
    forget_wrong_codes(&mut tx, user.id).await?;
    db::sessions::revoke_for_user(&mut tx, user.id, Some(current.session_id)).await?;
    db::login_challenges::delete_for_user(&mut tx, user.id).await?;
    record(&mut tx, user.id, user.id, ChangeAction::TwoFactorEnabled).await?;
    tx.commit().await?;
    Ok(backup_codes)
}
