//! Whether two-step sign-in is on for one's own account.

use domain::two_factor::TwoFactorStatus;

use crate::{AppContext, ServiceResult, auth::SignedIn};

/// Says whether it is on, whether a role insists on it, and how many backup
/// codes are left.
pub async fn get_status(ctx: &AppContext, current: &SignedIn) -> ServiceResult<TwoFactorStatus> {
    let mut conn = ctx.pool.acquire().await?;
    let user = &current.user;
    let backup_codes_left = if user.two_factor_enabled {
        db::user_two_factor::count_backup_codes_left(&mut conn, user.id).await?
    } else {
        0
    };
    Ok(TwoFactorStatus {
        is_enabled: user.two_factor_enabled,
        is_required: user.two_factor_required,
        backup_codes_left,
    })
}
