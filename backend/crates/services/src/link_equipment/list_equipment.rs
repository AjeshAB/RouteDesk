//! Listing the devices of a link.

use domain::{
    access::{Actor, catalogue::links},
    fields::RecordKind,
    links::Equipment,
};
use uuid::Uuid;

use crate::{AppContext, ServiceResult, links::load_link};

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
    if actor.is_customer() {
        for device in &mut equipment {
            device.details.hide_internal(RecordKind::Equipment);
        }
    }
    Ok(equipment)
}
