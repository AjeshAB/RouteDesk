//! Reading what a rule or a pause applies to.

use domain::alerts::{AlertOwner, AlertOwnerKind};
use uuid::Uuid;

/// Finds the owner from the columns of a row. A CHECK constraint makes sure that
/// at most one is filled in. With none, it is the company.
pub(crate) fn owner_of(
    project_id: Option<Uuid>,
    location_id: Option<Uuid>,
    link_id: Option<Uuid>,
) -> AlertOwner {
    [
        (AlertOwnerKind::Project, project_id),
        (AlertOwnerKind::Location, location_id),
        (AlertOwnerKind::Link, link_id),
    ]
    .into_iter()
    .find(|(_, id)| id.is_some())
    .map_or(AlertOwner::COMPANY, |(kind, id)| AlertOwner { kind, id })
}
