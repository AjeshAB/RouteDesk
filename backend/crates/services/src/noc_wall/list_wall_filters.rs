//! Listing saved filters of the NOC wall.

use domain::{access::Actor, noc_wall::WallFilter};

use super::shared::require_wall;
use crate::{AppContext, ServiceResult};

/// Lists the shared filters and the person's own.
pub async fn list_wall_filters(ctx: &AppContext, actor: &Actor) -> ServiceResult<Vec<WallFilter>> {
    require_wall(actor)?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::noc_wall_filters::list(&mut conn, actor.user_id).await?)
}
