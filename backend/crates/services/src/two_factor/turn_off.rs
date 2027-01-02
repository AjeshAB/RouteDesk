//! Turning two-step sign-in off for one's own account.

use domain::{change_log::ChangeAction, shared::DomainError, two_factor::SignInCode};

use super::shared::{
    accept_code, forget_wrong_codes, lock_key, record, refuse_code, require_not_blocked,
    require_own_password, require_password,
};
use crate::{AppContext, ServiceResult, auth::SignedIn};

/// Removes the app's secret and the backup codes, after the password and a code.
///
/// Refused while one of the person's roles insists on two-step sign-in. Somebody
/// who lost their phone signs in with a backup code, or asks an administrator to
/// reset it.
pub async fn turn_off(
    ctx: &AppContext,
    current: &SignedIn,
    password: String,
    typed_code: &str,
) -> ServiceResult<()> {
    require_own_password(current)?;
    let user = &current.user;
    if user.two_factor_required {
        return Err(DomainError::Forbidden(
            "Your role needs two-step sign-in, so it cannot be turned off.".to_owned(),
        )
        .into());
    }
    let code = SignInCode::parse(typed_code)?;

    let mut tx = ctx.pool.begin().await?;
    require_password(&mut tx, user.id, password).await?;
    require_not_blocked(&mut tx, user.id).await?;
    let key = match lock_key(ctx, &mut tx, user.id, &user.email).await? {
        Some((key, true)) => key,
        _ => {
            return Err(
                DomainError::Conflict("Two-step sign-in is off already.".to_owned()).into(),
            );
        }
    };
    if accept_code(&mut tx, user.id, &key, &code).await?.is_none() {
        tx.rollback().await?;
        return Err(refuse_code(ctx, user.id).await);
    }

    db::user_two_factor::delete(&mut tx, user.id).await?;
    forget_wrong_codes(&mut tx, user.id).await?;
    record(&mut tx, user.id, user.id, ChangeAction::TwoFactorDisabled).await?;
    tx.commit().await?;
    Ok(())
}
