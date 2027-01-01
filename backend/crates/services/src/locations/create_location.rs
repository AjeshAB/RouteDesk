//! Adding a location.

use domain::{
    access::{Actor, catalogue::locations},
    change_log::{ChangeAction, Changes, EntityType},
    locations::{Location, NewLocation},
};
use uuid::Uuid;

use super::shared::{check_input, explain_failed_write, load_location};
use crate::{AppContext, ServiceResult, projects::load_project, shared::record_change};

/// Adds a location to a project.
pub async fn create_location(
    ctx: &AppContext,
    actor: &Actor,
    new: NewLocation,
) -> ServiceResult<Location> {
    actor.require(locations::CREATE)?;
    let mut tx = ctx.pool.begin().await?;
    load_project(&mut tx, actor, new.project_id).await?;
    let input = check_input(&mut tx, new.location).await?;
    let id = Uuid::now_v7();
    db::locations::insert(&mut tx, id, new.project_id, &input)
        .await
        .map_err(explain_failed_write)?;
    let created = load_location(&mut tx, actor, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Location, id),
        ChangeAction::Created,
        Changes::between(None, Some(&created)),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
