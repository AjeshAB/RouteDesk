//! Counting links by status.

use domain::{
    access::{Actor, catalogue::monitoring},
    monitoring::{LONGEST_GAP_MINUTES, MonitorFilter, MonitorSummary},
};

use crate::{AppContext, ServiceResult};

/// Counts the links of each status, and notices when checks have stopped.
/// Customers only count those of their own projects.
pub async fn get_monitor_summary(
    ctx: &AppContext,
    actor: &Actor,
    filter: MonitorFilter,
) -> ServiceResult<MonitorSummary> {
    actor.require(monitoring::VIEW)?;
    let filter = MonitorFilter {
        visible_to: actor.limited_to(),
        ..filter
    };
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::link_monitors::summary(&mut conn, &filter, LONGEST_GAP_MINUTES).await?)
}
