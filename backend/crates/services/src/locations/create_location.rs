//! Adding a location.

use domain::{
    access::{Actor, catalogue::locations},
    change_log::{ChangeAction, Changes, EntityType},
    locations::{Location, NewLocation},
};
use sqlx::PgConnection;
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
    let created = add_location(&mut tx, actor, new).await?;
    tx.commit().await?;
    Ok(created)
}

/// Adds a location as part of a larger change. The caller checks the permission
/// and owns the transaction.
pub(crate) async fn add_location(
    conn: &mut PgConnection,
    actor: &Actor,
    new: NewLocation,
) -> ServiceResult<Location> {
    load_project(conn, actor, new.project_id).await?;
    let input = check_input(conn, new.location).await?;
    let id = Uuid::now_v7();
    db::locations::insert(conn, id, new.project_id, &input)
        .await
        .map_err(explain_failed_write)?;
    let created = load_location(conn, actor, id).await?;
    record_change(
        conn,
        actor,
        (EntityType::Location, id),
        ChangeAction::Created,
        Changes::between(None, Some(&created)),
    )
    .await?;
    Ok(created)
}
