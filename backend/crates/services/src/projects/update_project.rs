//! Changing a project.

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

/// Stores changed details.
pub async fn update_project(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: ProjectInput,
) -> ServiceResult<Project> {
    actor.require(projects::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let input = input.checked(&load_fields(&mut tx, RecordKind::Project).await?)?;
    let before = load_project(&mut tx, actor, id).await?;
    db::projects::update(&mut tx, id, &input)
        .await
        .map_err(explain_name_taken)?;
    let after = load_project(&mut tx, actor, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Project, id),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&after)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
