//! Listing our registrations.

use domain::{
    access::{
        Actor,
        catalogue::{projects, settings},
    },
    sellers::Seller,
};

use crate::{AppContext, ServiceResult};

/// Lists sellers, for the settings and for people who choose one for a customer.
pub async fn list_sellers(ctx: &AppContext, actor: &Actor) -> ServiceResult<Vec<Seller>> {
    actor.require_any(&[settings::VIEW, projects::EDIT])?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::sellers::list(&mut conn).await?)
}
