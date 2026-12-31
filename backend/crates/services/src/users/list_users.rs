//! Listing users.

use domain::{
    access::{Actor, catalogue::users},
    shared::{Page, PageRequest},
    users::{User, UserFilter},
};

use crate::{AppContext, ServiceResult};

/// Lists users that match the filter, one page at a time.
pub async fn list_users(
    ctx: &AppContext,
    actor: &Actor,
    filter: &UserFilter,
    page: PageRequest,
) -> ServiceResult<Page<User>> {
    actor.require(users::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let total = db::users::count(&mut conn, filter).await?;
    let items = db::users::list(&mut conn, filter, page).await?;
    Ok(Page::new(items, total, page))
}
