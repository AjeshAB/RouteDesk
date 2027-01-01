//! What the NOC wall can be filtered by.

use domain::{
    access::{Actor, catalogue::noc_wall},
    monitoring::MonitorFilterChoices,
};

use crate::{AppContext, ServiceResult};

/// Lists the entries of all filters of the wall, from every project.
pub async fn get_wall_filter_choices(
    ctx: &AppContext,
    actor: &Actor,
) -> ServiceResult<MonitorFilterChoices> {
    actor.require_staff()?;
    actor.require(noc_wall::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::monitor_filters::choices(&mut conn, None).await?)
}
