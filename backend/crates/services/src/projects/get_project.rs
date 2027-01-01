//! Opening one project.

use domain::{
    access::{Actor, catalogue::projects},
    fields::RecordKind,
    projects::Project,
};
use uuid::Uuid;

use super::shared::load_project;
use crate::{AppContext, ServiceResult, shared::hide_from_customer};

/// Loads one project. Customers get it without its internal details.
pub async fn get_project(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<Project> {
    actor.require(projects::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let mut project = load_project(&mut conn, actor, id).await?;
    hide_from_customer(
        &mut conn,
        actor,
        RecordKind::Project,
        [&mut project.details],
    )
    .await?;
    Ok(project)
}
