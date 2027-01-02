//! Keeping the mail log short.

use domain::mail_logs::KEEP_DAYS;

use crate::{AppContext, ServiceResult};

/// Removes lines older than [`KEEP_DAYS`]. Runs on a timer, so there is nobody
/// whose permission could be checked. Returns how many went.
pub async fn delete_old_mail_logs(ctx: &AppContext) -> ServiceResult<u64> {
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::mail_logs::delete_old(&mut conn, KEEP_DAYS).await?)
}
