//! Listing projects.

use domain::{
    access::{Actor, catalogue::projects},
    fields::RecordKind,
    projects::{Project, ProjectFilter},
    shared::{Page, PageRequest},
};

use crate::{AppContext, ServiceResult};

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
    if actor.is_customer() {
        for project in &mut projects {
            project.details.hide_internal(RecordKind::Project);
        }
    }
    Ok(Page::new(projects, total, page))
}
