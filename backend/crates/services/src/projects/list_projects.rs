//! Listing projects.

use domain::{
    access::{Actor, catalogue::projects},
    fields::RecordKind,
    projects::{Project, ProjectFilter},
    shared::{Page, PageRequest},
};

use crate::{AppContext, ServiceResult, shared::hide_from_customer};

/// Lists projects that match the filter, one page at a time.
///
/// Customers only get their own, without internal details.
pub async fn list_projects(
    ctx: &AppContext,
    actor: &Actor,
    filter: ProjectFilter,
    page: PageRequest,
) -> ServiceResult<Page<Project>> {
    actor.require(projects::VIEW)?;
    let filter = ProjectFilter {
        visible_to: actor.limited_to(),
        ..filter
    };
    let mut conn = ctx.pool.acquire().await?;
    let (mut projects, total) = db::projects::list(&mut conn, &filter, page).await?;
    let details = projects.iter_mut().map(|project| &mut project.details);
    hide_from_customer(&mut conn, actor, RecordKind::Project, details).await?;
    Ok(Page::new(projects, total, page))
}
