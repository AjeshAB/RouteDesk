//! Getting new backup codes.

use domain::{change_log::ChangeAction, shared::DomainError, two_factor::SignInCode};

use super::shared::{
    accept_code, forget_wrong_codes, issue_backup_codes, lock_key, record, refuse_code,
    require_not_blocked, require_own_password, require_password,
};
use crate::{AppContext, ServiceResult, auth::SignedIn};

/// Replaces the backup codes with new ones, after the password and a code.
///
/// The old codes stop working, used or not. The new ones are shown only this
/// once.
pub async fn replace_backup_codes(
    ctx: &AppContext,
    current: &SignedIn,
    password: String,
    typed_code: &str,
) -> ServiceResult<Vec<String>> {
    require_own_password(current)?;
    let code = SignInCode::parse(typed_code)?;
    let user = &current.user;

    let mut tx = ctx.pool.begin().await?;
    require_password(&mut tx, user.id, password).await?;
    require_not_blocked(&mut tx, user.id).await?;
    let key = match lock_key(ctx, &mut tx, user.id, &user.email).await? {
        Some((key, true)) => key,
        _ => return Err(DomainError::Conflict("Two-step sign-in is off.".to_owned()).into()),
    };
    if accept_code(&mut tx, user.id, &key, &code).await?.is_none() {
        tx.rollback().await?;
        return Err(refuse_code(ctx, user.id).await);
    }

    let backup_codes = issue_backup_codes(&mut tx, user.id).await?;
    forget_wrong_codes(&mut tx, user.id).await?;
    record(&mut tx, user.id, user.id, ChangeAction::BackupCodesReplaced).await?;
    tx.commit().await?;
    Ok(backup_codes)
}
