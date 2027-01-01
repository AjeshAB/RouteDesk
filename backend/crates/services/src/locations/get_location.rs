//! Opening one location.

use domain::{
    access::{Actor, catalogue::locations},
    fields::RecordKind,
    locations::Location,
};
use uuid::Uuid;

use super::shared::load_location;
use crate::{AppContext, ServiceResult};

/// Loads one location. Customers get it without its internal details.
pub async fn get_location(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<Location> {
    actor.require(locations::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let mut location = load_location(&mut conn, actor, id).await?;
    if actor.is_customer() {
        location.details.hide_internal(RecordKind::Location);
    }
    Ok(location)
}
