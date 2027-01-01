//! Listing calendars.

use domain::{
    access::{Actor, catalogue::tickets},
    work_calendars::WorkCalendar,
};

use crate::{AppContext, ServiceResult};

/// Lists every calendar.
pub async fn list_work_calendars(
    ctx: &AppContext,
    actor: &Actor,
) -> ServiceResult<Vec<WorkCalendar>> {
    actor.require(tickets::CONFIGURE)?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::work_calendars::list(&mut conn).await?)
}
