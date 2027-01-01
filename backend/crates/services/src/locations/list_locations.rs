//! Listing locations.

use domain::{
    access::{Actor, catalogue::locations},
    fields::RecordKind,
    locations::{Location, LocationFilter},
    shared::{Page, PageRequest},
};

use crate::{AppContext, ServiceResult, shared::hide_from_customer};

/// Lists locations that match the filter, one page at a time.
///
/// Customers only get those of their own projects, without internal details.
pub async fn list_locations(
    ctx: &AppContext,
    actor: &Actor,
    filter: LocationFilter,
    page: PageRequest,
) -> ServiceResult<Page<Location>> {
    actor.require(locations::VIEW)?;
    let filter = LocationFilter {
        visible_to: actor.limited_to(),
        ..filter
    };
    let mut conn = ctx.pool.acquire().await?;
    let (mut locations, total) = db::locations::list(&mut conn, &filter, page).await?;
    let details = locations.iter_mut().map(|location| &mut location.details);
    hide_from_customer(&mut conn, actor, RecordKind::Location, details).await?;
    Ok(Page::new(locations, total, page))
}
