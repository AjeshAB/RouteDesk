//! Listing logged-in devices.

use chrono::Utc;
use domain::{
    access::{Actor, catalogue::devices},
    sessions::DeviceSession,
    shared::{Page, PageRequest},
};

use crate::{AppContext, ServiceResult};

/// Lists the open logins of all users, most recently used first.
pub async fn list_devices(
    ctx: &AppContext,
    actor: &Actor,
    search: Option<&str>,
    page: PageRequest,
) -> ServiceResult<Page<DeviceSession>> {
    actor.require(devices::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let idle_cutoff = ctx.session_policy.idle_cutoff(Utc::now());
    let total = db::sessions::count_open(&mut conn, idle_cutoff, search).await?;
    let items =
        db::sessions::list_open(&mut conn, idle_cutoff, search, page.limit(), page.offset())
            .await?;
    Ok(Page::new(items, total, page))
}
