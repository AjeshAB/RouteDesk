//! Listing a person's own alerts.

use domain::{
    access::Actor,
    alerts::Alert,
    shared::{Page, PageRequest},
};

use crate::{AppContext, ServiceResult};

/// A page of alerts.
#[derive(Debug)]
pub struct AlertList {
    /// The alerts, newest first.
    pub page: Page<Alert>,
    /// How many are still true and were not seen, on all pages.
    pub unread: i64,
}

/// Lists the alerts that the person was told about.
///
/// Needs no permission besides a login: whoever set the rule decided that this
/// person should know.
pub async fn list_alerts(
    ctx: &AppContext,
    actor: &Actor,
    only_open: bool,
    page: PageRequest,
) -> ServiceResult<AlertList> {
    let mut conn = ctx.pool.acquire().await?;
    let (alerts, total) =
        db::alerts::list_for_user(&mut conn, actor.user_id, only_open, page).await?;
    Ok(AlertList {
        page: Page::new(alerts, total, page),
        unread: db::alerts::count_unread(&mut conn, actor.user_id).await?,
    })
}
