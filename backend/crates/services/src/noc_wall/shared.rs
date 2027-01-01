//! Helpers for the services of saved filters.

use domain::{
    access::{Actor, catalogue::noc_wall},
    noc_wall::{WallFilter, WallFilterInput},
    shared::DomainError,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::ServiceResult;

/// Loads a filter that the person can use.
pub(super) async fn load_filter(
    conn: &mut PgConnection,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<WallFilter> {
    let found = db::noc_wall_filters::find(conn, actor.user_id, id).await?;
    Ok(found.ok_or(DomainError::NotFound("The filter"))?)
}

/// Checks input, and that the person may share if they want to.
pub(super) fn check_input(actor: &Actor, input: WallFilterInput) -> ServiceResult<WallFilterInput> {
    if input.is_shared {
        actor.require(noc_wall::SHARE_FILTERS)?;
    }
    Ok(input.checked()?)
}

/// What the change log keeps of a filter.
pub(super) fn logged(filter: &WallFilter) -> WallFilterInput {
    WallFilterInput {
        name: filter.name.clone(),
        is_shared: filter.is_shared,
        settings: filter.settings.clone(),
    }
}

/// Checks that the person may use the wall at all.
pub(super) fn require_wall(actor: &Actor) -> ServiceResult<()> {
    actor.require_staff()?;
    actor.require(noc_wall::VIEW)?;
    Ok(())
}
