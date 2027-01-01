//! Listing the choices of all lists.

use domain::{access::Actor, lists::ListOption};

use crate::{AppContext, ServiceResult};

/// Lists every choice of every list, in order.
///
/// Needs no permission besides a login: the names are not secret, and every form
/// and filter shows them.
pub async fn list_options(ctx: &AppContext, _actor: &Actor) -> ServiceResult<Vec<ListOption>> {
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::lists::list(&mut conn).await?)
}
