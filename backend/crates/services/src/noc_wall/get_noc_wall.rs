//! Loading the NOC wall.

use domain::{
    access::{
        Actor,
        catalogue::{noc_wall, tickets},
    },
    monitoring::{LONGEST_GAP_MINUTES, MonitorFilter},
    noc_wall::{MAX_WALL_LINKS, NocWall, WallSort, WallStatus, count_locations},
};

use crate::{AppContext, ServiceResult};

/// Loads the links that are down or weak across all projects, with counts for
/// the top of the board. Staff only, because it covers every customer.
pub async fn get_noc_wall(
    ctx: &AppContext,
    actor: &Actor,
    filter: MonitorFilter,
    status: Option<WallStatus>,
    sort: WallSort,
) -> ServiceResult<NocWall> {
    actor.require_staff()?;
    actor.require(noc_wall::VIEW)?;
    let filter = MonitorFilter {
        visible_to: None,
        ..filter
    };
    // Open tickets show only to people who may open them.
    let with_tickets = actor.require(tickets::VIEW).is_ok();
    let mut conn = ctx.pool.acquire().await?;
    let summary = db::link_monitors::summary(&mut conn, &filter, LONGEST_GAP_MINUTES).await?;
    let limit = i64::from(MAX_WALL_LINKS);
    let mut links =
        db::noc_wall::list(&mut conn, &filter, status, sort, with_tickets, limit + 1).await?;
    let is_cut = links.len() > MAX_WALL_LINKS as usize;
    links.truncate(MAX_WALL_LINKS as usize);
    let (locations_down, locations_on_backup) = count_locations(&links);
    Ok(NocWall {
        down: summary.down,
        weak: summary.weak,
        up: summary.up,
        locations_down,
        locations_on_backup,
        last_checked_at: summary.last_checked_at,
        is_stopped: summary.is_stopped,
        links,
        is_cut,
    })
}
