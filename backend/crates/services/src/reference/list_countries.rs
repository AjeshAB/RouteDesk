//! Listing countries and their states.

use domain::{access::Actor, places::Country};

use crate::{AppContext, ServiceResult};

/// Lists countries with their states. Public knowledge, so any login will do.
pub async fn list_countries(ctx: &AppContext, _actor: &Actor) -> ServiceResult<Vec<Country>> {
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::countries::list(&mut conn).await?)
}
