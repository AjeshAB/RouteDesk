//! Helpers for the services of projects.

use domain::{access::Actor, projects::Project, shared::DomainError};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{ServiceError, ServiceResult, shared::explain_constraint};

/// Loads a project, if the person can see it. Others are told that it does not exist.
pub(crate) async fn load_project(
    conn: &mut PgConnection,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<Project> {
    let found = db::projects::find(conn, id, actor.limited_to()).await?;
    Ok(found.ok_or(DomainError::NotFound("The project"))?)
}

/// Explains a failed write when the name is in use.
pub(super) fn explain_name_taken(error: sqlx::Error) -> ServiceError {
    explain_constraint(
        error,
        "projects_name_unique",
        DomainError::field("name", "Another project already has this name."),
    )
}
