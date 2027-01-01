//! Helpers for the services of alerts.

use domain::{
    access::Actor,
    alerts::{AlertOwner, AlertOwnerKind, AlertTarget},
    shared::DomainError,
};
use sqlx::PgConnection;

use crate::{ServiceResult, links::load_link, locations::load_location, projects::load_project};

/// Finds the records whose rules reach an owner, and checks that the person can
/// see it.
pub(super) async fn load_target(
    conn: &mut PgConnection,
    actor: &Actor,
    owner: AlertOwner,
) -> ServiceResult<AlertTarget> {
    let (project_id, location_id, link_id) = match (owner.kind, owner.id) {
        (AlertOwnerKind::Company, _) => (None, None, None),
        (AlertOwnerKind::Project, Some(id)) => {
            (Some(load_project(conn, actor, id).await?.id), None, None)
        }
        (AlertOwnerKind::Location, Some(id)) => {
            let location = load_location(conn, actor, id).await?;
            (Some(location.project_id), Some(id), None)
        }
        (AlertOwnerKind::Link, Some(id)) => {
            let link = load_link(conn, actor, id).await?;
            (Some(link.project_id), Some(link.location_id), Some(id))
        }
        (_, None) => return Err(DomainError::field("owner_id", "Choose a record.").into()),
    };
    Ok(AlertTarget {
        project_id,
        location_id,
        link_id,
    })
}
