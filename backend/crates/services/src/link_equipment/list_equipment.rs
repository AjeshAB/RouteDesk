//! Listing the devices of a link.

use domain::{
    access::{Actor, catalogue::links},
    fields::RecordKind,
    links::Equipment,
};
use uuid::Uuid;

use crate::{AppContext, ServiceResult, links::load_link, shared::hide_from_customer};

/// Lists the devices of a link. Customers get them without internal details.
pub async fn list_equipment(
    ctx: &AppContext,
    actor: &Actor,
    link_id: Uuid,
) -> ServiceResult<Vec<Equipment>> {
    actor.require(links::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    load_link(&mut conn, actor, link_id).await?;
    let mut equipment = db::equipment::list(&mut conn, link_id).await?;
    let details = equipment.iter_mut().map(|device| &mut device.details);
    hide_from_customer(&mut conn, actor, RecordKind::Equipment, details).await?;
    Ok(equipment)
}
