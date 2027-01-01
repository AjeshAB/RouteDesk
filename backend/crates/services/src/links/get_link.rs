//! Opening one link.

use domain::{
    access::{Actor, catalogue::links},
    fields::RecordKind,
    links::Link,
};
use uuid::Uuid;

use super::shared::load_link;
use crate::{AppContext, ServiceResult, shared::hide_from_customer};

/// Loads one link. Customers get it without its internal details.
pub async fn get_link(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<Link> {
    actor.require(links::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let mut link = load_link(&mut conn, actor, id).await?;
    hide_from_customer(&mut conn, actor, RecordKind::Link, [&mut link.details]).await?;
    Ok(link)
}
