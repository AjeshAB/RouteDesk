//! Listing pauses.

use domain::{
    access::{Actor, catalogue::alerts},
    alerts::{AlertOwner, AlertPause},
};

use super::shared::load_target;
use crate::{AppContext, ServiceResult};

/// Lists the running pauses that reach a record: its own, and those further up.
pub async fn list_alert_pauses(
    ctx: &AppContext,
    actor: &Actor,
    owner: AlertOwner,
) -> ServiceResult<Vec<AlertPause>> {
    actor.require(alerts::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let target = load_target(&mut conn, actor, owner).await?;
    let mut pauses = db::alert_pauses::list_running(&mut conn).await?;
    pauses.retain(|pause| target.owners().any(|owner| owner == pause.owner));
    Ok(pauses)
}
