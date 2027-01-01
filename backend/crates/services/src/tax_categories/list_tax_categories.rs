//! Listing tax categories.

use domain::{
    access::{
        Actor,
        catalogue::{charges, settings},
    },
    tax::TaxCategory,
};

use crate::{AppContext, ServiceResult};

/// Lists tax categories with their rates, for the settings and for people who
/// enter prices.
pub async fn list_tax_categories(
    ctx: &AppContext,
    actor: &Actor,
) -> ServiceResult<Vec<TaxCategory>> {
    actor.require_any(&[settings::VIEW, charges::EDIT, charges::EDIT_COSTS])?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::tax_categories::list(&mut conn).await?)
}
