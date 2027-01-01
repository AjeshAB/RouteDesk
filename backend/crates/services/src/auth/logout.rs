//! Logging out of this device.

use super::SignedIn;
use crate::{AppContext, ServiceResult};

/// Ends the current session.
pub async fn logout(ctx: &AppContext, current: &SignedIn) -> ServiceResult<()> {
    let mut conn = ctx.pool.acquire().await?;
    db::sessions::revoke(&mut conn, current.session_id).await?;
    Ok(())
}
