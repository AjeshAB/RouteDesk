//! Adding a project.

use domain::{
    access::{Actor, catalogue::projects},
    change_log::{ChangeAction, Changes, EntityType},
    fields::RecordKind,
    projects::{Project, ProjectInput},
};
use uuid::Uuid;

use super::shared::{explain_name_taken, load_project};
use crate::{
    AppContext, ServiceResult,
    shared::{load_fields, record_change},
};

/// Adds a project.
pub async fn create_project(
    ctx: &AppContext,
    actor: &Actor,
    input: ProjectInput,
) -> ServiceResult<Project> {
    actor.require(projects::CREATE)?;
    let id = Uuid::now_v7();
    let mut tx = ctx.pool.begin().await?;
    let input = input.checked(&load_fields(&mut tx, RecordKind::Project).await?)?;
    db::projects::insert(&mut tx, id, &input)
        .await
        .map_err(explain_name_taken)?;
    let created = load_project(&mut tx, actor, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Project, id),
        ChangeAction::Created,
        Changes::between(None, Some(&created)),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
