//! Naming the record that something else belongs to.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

/// Kind of record that contacts and files can belong to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RecordOwnerKind {
    /// A project.
    Project,
    /// A location.
    Location,
    /// An ISP.
    Isp,
    /// A link.
    Link,
    /// A ticket, which has files but no contacts.
    Ticket,
}

/// The record that a contact or a file belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct RecordOwner {
    /// Kind of record.
    pub kind: RecordOwnerKind,
    /// Its id.
    pub id: Uuid,
}

impl RecordOwner {
    /// The id if the owner is of the given kind. Each kind has its own column.
    pub fn id_if(self, kind: RecordOwnerKind) -> Option<Uuid> {
        (self.kind == kind).then_some(self.id)
    }

    /// Finds the owner among the columns of a row, of which one is filled in.
    pub fn from_columns(
        project_id: Option<Uuid>,
        location_id: Option<Uuid>,
        isp_id: Option<Uuid>,
        link_id: Option<Uuid>,
        ticket_id: Option<Uuid>,
    ) -> Option<Self> {
        [
            (RecordOwnerKind::Project, project_id),
            (RecordOwnerKind::Location, location_id),
            (RecordOwnerKind::Isp, isp_id),
            (RecordOwnerKind::Link, link_id),
            (RecordOwnerKind::Ticket, ticket_id),
        ]
        .into_iter()
        .find_map(|(kind, id)| Some(Self { kind, id: id? }))
    }
}
