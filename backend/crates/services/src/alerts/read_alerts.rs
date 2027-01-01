//! Marking alerts as seen.

use domain::access::Actor;

use crate::{AppContext, ServiceResult};

/// Marks all alerts of the person as seen. Others are not affected, and reminders
/// go on until somebody takes care of an alert.
pub async fn read_alerts(ctx: &AppContext, actor: &Actor) -> ServiceResult<()> {
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::alerts::mark_read(&mut conn, actor.user_id).await?)
}
