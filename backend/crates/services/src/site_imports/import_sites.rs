//! Importing a file.

use domain::{
    access::Actor,
    links::NewLink,
    locations::NewLocation,
    shared::DomainError,
    site_imports::{ImportCounts, PlannedSite},
};
use sqlx::PgConnection;
use uuid::Uuid;

use super::shared::{load_plan, read_file, require_import};
use crate::{AppContext, ServiceError, ServiceResult, links::add_link, locations::add_location};

/// Adds all locations and links of a file to a project, or none of them if
/// anything is wrong. Everything goes through the same services as a form, so
/// each record gets its history.
pub async fn import_sites(
    ctx: &AppContext,
    actor: &Actor,
    project_id: Uuid,
    file: Vec<u8>,
) -> ServiceResult<ImportCounts> {
    require_import(actor)?;
    let sheet = read_file(file).await?;
    let mut tx = ctx.pool.begin().await?;
    let plan = load_plan(&mut tx, actor, project_id, &sheet).await?;
    if plan.preview.problem_count > 0 {
        return Err(DomainError::Conflict(
            "This file has mistakes, so nothing was imported. Check it again to see them."
                .to_owned(),
        )
        .into());
    }
    for site in plan.sites {
        add_site(&mut tx, actor, project_id, site)
            .await
            .map_err(explain_late_problem)?;
    }
    tx.commit().await?;
    Ok(plan.preview.counts)
}

/// Adds one location, if it is new, and its links.
async fn add_site(
    conn: &mut PgConnection,
    actor: &Actor,
    project_id: Uuid,
    site: PlannedSite,
) -> ServiceResult<()> {
    let mut location_id = site.existing_id;
    if let Some(location) = site.location {
        let new = NewLocation {
            project_id,
            location,
        };
        location_id = Some(add_location(conn, actor, new).await?.id);
    }
    let location_id = location_id.ok_or(DomainError::NotFound("The location"))?;
    for link in site.links {
        let new = NewLink {
            location_id,
            is_installed: link.is_installed,
            live_on: link.live_on,
            // A file with many sites would flood the teams with tickets.
            raise_ticket: false,
            link: link.link,
        };
        add_link(conn, actor, new).await?;
    }
    Ok(())
}

/// The file was right a moment ago. If a record is refused now, someone else
/// changed the project in between.
fn explain_late_problem(error: ServiceError) -> ServiceError {
    match error {
        ServiceError::Domain(_) => DomainError::Conflict(
            "Someone changed this project just now, so nothing was imported. Check the file again."
                .to_owned(),
        )
        .into(),
        error => error,
    }
}
