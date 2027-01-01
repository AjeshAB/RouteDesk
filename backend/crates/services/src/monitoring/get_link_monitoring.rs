//! Opening the monitoring of one link.

use domain::{
    access::{Actor, catalogue::monitoring},
    monitoring::MonitoringDetails,
};
use uuid::Uuid;

use super::shared::describe;
use crate::{AppContext, ServiceResult, links::load_link};

/// Says how a link is monitored and where it stands. Customers only reach links of
/// their own projects.
pub async fn get_link_monitoring(
    ctx: &AppContext,
    actor: &Actor,
    link_id: Uuid,
) -> ServiceResult<MonitoringDetails> {
    actor.require(monitoring::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let link = load_link(&mut conn, actor, link_id).await?;
    describe(&mut conn, &link).await
}
