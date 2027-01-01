//! Counting links by status.

use domain::{
    access::{Actor, catalogue::monitoring},
    monitoring::{LONGEST_GAP_MINUTES, MonitorSummary},
};

use crate::{AppContext, ServiceResult};

/// Counts the links of each status, and notices when checks have stopped.
/// Customers only count those of their own projects.
pub async fn get_monitor_summary(ctx: &AppContext, actor: &Actor) -> ServiceResult<MonitorSummary> {
    actor.require(monitoring::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::link_monitors::summary(&mut conn, actor.limited_to(), LONGEST_GAP_MINUTES).await?)
}
