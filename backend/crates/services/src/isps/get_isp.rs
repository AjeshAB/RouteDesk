//! Opening one ISP.

use domain::{
    access::{Actor, catalogue::isps},
    isps::Isp,
};
use uuid::Uuid;

use super::shared::load_isp;
use crate::{AppContext, ServiceResult};

/// Loads one ISP.
pub async fn get_isp(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<Isp> {
    actor.require(isps::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    load_isp(&mut conn, id).await
}
