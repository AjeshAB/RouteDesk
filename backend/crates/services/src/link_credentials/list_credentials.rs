//! Listing the logins of a link.

use domain::{
    access::{Actor, catalogue::links},
    links::Credential,
};
use uuid::Uuid;

use super::shared::require_staff;
use crate::{AppContext, ServiceResult, links::load_link};

/// Lists the logins of a link, without their passwords.
pub async fn list_credentials(
    ctx: &AppContext,
    actor: &Actor,
    link_id: Uuid,
) -> ServiceResult<Vec<Credential>> {
    actor.require(links::VIEW)?;
    require_staff(actor)?;
    let mut conn = ctx.pool.acquire().await?;
    load_link(&mut conn, actor, link_id).await?;
    Ok(db::link_credentials::list(&mut conn, link_id).await?)
}
