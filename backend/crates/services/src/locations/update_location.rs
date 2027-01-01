//! Changing a location.

use domain::{
    access::{Actor, catalogue::locations},
    change_log::{ChangeAction, Changes, EntityType},
    locations::{Location, LocationInput},
};
use uuid::Uuid;

use super::shared::{check_input, explain_failed_write, load_location};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Stores changed details.
pub async fn update_location(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: LocationInput,
) -> ServiceResult<Location> {
    actor.require(locations::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_location(&mut tx, actor, id).await?;
    let input = check_input(&mut tx, input).await?;
    db::locations::update(&mut tx, id, &input)
        .await
        .map_err(explain_failed_write)?;
    let after = load_location(&mut tx, actor, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Location, id),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&after)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
