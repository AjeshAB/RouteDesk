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
    /// A ticket. Like those below, it has files but no contacts.
    Ticket,
    /// A payment to an ISP.
    IspPayment,
    /// An expense.
    Expense,
}

/// The record that a contact or a file belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct RecordOwner {
    /// Kind of record.
    pub kind: RecordOwnerKind,
    /// Its id.
    pub id: Uuid,
}

impl RecordOwnerKind {
    /// Whether such a record has people to call.
    pub fn has_contacts(self) -> bool {
        !matches!(self, Self::Ticket | Self::IspPayment | Self::Expense)
    }

    /// Whether its files are for staff alone, whatever somebody chooses.
    pub fn is_internal(self) -> bool {
        matches!(self, Self::IspPayment | Self::Expense)
    }
}

impl RecordOwner {
    /// The id if the owner is of the given kind. Each kind has its own column.
    pub fn id_if(self, kind: RecordOwnerKind) -> Option<Uuid> {
        (self.kind == kind).then_some(self.id)
    }

    /// Finds the owner among the columns of a row, of which one is filled in.
    pub fn from_columns(
        columns: impl IntoIterator<Item = (RecordOwnerKind, Option<Uuid>)>,
    ) -> Option<Self> {
        columns
            .into_iter()
            .find_map(|(kind, id)| Some(Self { kind, id: id? }))
    }
}
