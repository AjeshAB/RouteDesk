//! Helpers for the services of imports.

use chrono::Utc;
use domain::{
    access::{
        Actor,
        catalogue::{isps, links, locations, projects},
    },
    fields::RecordKind,
    shared::DomainError,
    site_imports::{ImportPlan, ImportReference, Sheet, plan_import},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{ServiceError, ServiceResult, projects::load_project, shared::load_fields};

/// Checks that a person may import.
///
/// An import adds locations and links. Its template and its messages also name
/// what the project has already, its billing profiles and the ISPs.
pub(super) fn require_import(actor: &Actor) -> Result<(), DomainError> {
    for permission in [
        locations::CREATE,
        links::CREATE,
        locations::VIEW,
        links::VIEW,
        projects::VIEW,
        isps::VIEW,
    ] {
        actor.require(permission)?;
    }
    Ok(())
}

/// Loads what a file for this project is compared with.
pub(super) async fn load_reference(
    conn: &mut PgConnection,
    actor: &Actor,
    project_id: Uuid,
) -> ServiceResult<ImportReference> {
    load_project(conn, actor, project_id).await?;
    Ok(ImportReference {
        today: Utc::now().date_naive(),
        countries: db::countries::list(conn).await?,
        options: db::lists::list(conn).await?,
        isps: db::isps::list(conn).await?,
        billing_profiles: db::billing_profiles::list(conn, project_id).await?,
        location_fields: load_fields(conn, RecordKind::Location).await?,
        link_fields: load_fields(conn, RecordKind::Link).await?,
        sites: db::site_imports::list_sites(conn, project_id).await?,
    })
}

/// Reads a file. Unpacking takes a moment, so it happens away from the threads
/// that answer requests.
pub(super) async fn read_file(file: Vec<u8>) -> ServiceResult<Sheet> {
    tokio::task::spawn_blocking(move || documents::read_site_import(&file))
        .await
        .map_err(|error| ServiceError::Internal(format!("reading a spreadsheet: {error}")))?
        .map_err(ServiceError::from)
}

/// Works out what a sheet would do to a project.
pub(super) async fn load_plan(
    conn: &mut PgConnection,
    actor: &Actor,
    project_id: Uuid,
    sheet: &Sheet,
) -> ServiceResult<ImportPlan> {
    let reference = load_reference(conn, actor, project_id).await?;
    Ok(plan_import(sheet, &reference)?)
}
