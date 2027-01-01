//! What monitored links can be filtered by.

use domain::{
    access::{Actor, catalogue::monitoring},
    monitoring::MonitorFilterChoices,
};

use crate::{AppContext, ServiceResult};

/// Lists the entries of all filters. Customers only get what their own links have.
pub async fn get_monitor_filters(
    ctx: &AppContext,
    actor: &Actor,
) -> ServiceResult<MonitorFilterChoices> {
    actor.require(monitoring::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::monitor_filters::choices(&mut conn, actor.limited_to()).await?)
}
