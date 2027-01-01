//! Opening one link.

use domain::{
    access::{Actor, catalogue::links},
    fields::RecordKind,
    links::Link,
};
use uuid::Uuid;

use super::shared::load_link;
use crate::{AppContext, ServiceResult};

/// Loads one link. Customers get it without its internal details.
pub async fn get_link(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<Link> {
    actor.require(links::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let mut link = load_link(&mut conn, actor, id).await?;
    if actor.is_customer() {
        link.details.hide_internal(RecordKind::Link);
    }
    Ok(link)
}
