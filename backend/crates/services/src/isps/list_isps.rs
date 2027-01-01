//! Listing ISPs.

use domain::{
    access::{Actor, catalogue::isps},
    isps::Isp,
};

use crate::{AppContext, ServiceResult};

/// Lists every ISP, by name.
pub async fn list_isps(ctx: &AppContext, actor: &Actor) -> ServiceResult<Vec<Isp>> {
    actor.require(isps::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::isps::list(&mut conn).await?)
}
