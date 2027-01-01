//! What a rule or a pause applies to.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::stored_enum;

stored_enum! {
    /// How far a rule reaches, widest first.
    pub enum AlertOwnerKind {
        /// Everything.
        Company = "company",
        /// One project with its locations and links.
        Project = "project",
        /// One location with its links.
        Location = "location",
        /// One link.
        Link = "link",
    }
}

/// The record that a rule or a pause belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct AlertOwner {
    /// Kind of record.
    pub kind: AlertOwnerKind,
    /// Its id. Empty for the company.
    pub id: Option<Uuid>,
}

impl AlertOwner {
    /// The whole company.
    pub const COMPANY: Self = Self {
        kind: AlertOwnerKind::Company,
        id: None,
    };

    /// The id if the owner is of the given kind. Each kind has its own column.
    pub fn id_if(self, kind: AlertOwnerKind) -> Option<Uuid> {
        self.id.filter(|_| self.kind == kind)
    }
}

/// What an alert is about: a link with everything above it, or less.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlertTarget {
    /// The project. Empty when the rules of the company are looked at, and for a
    /// ticket about no project.
    pub project_id: Option<Uuid>,
    /// The location, unless it is about the whole project.
    pub location_id: Option<Uuid>,
    /// The link, unless it is about the whole location.
    pub link_id: Option<Uuid>,
}

impl AlertTarget {
    /// Everything whose rules reach the target, closest first.
    pub fn owners(self) -> impl Iterator<Item = AlertOwner> {
        let records = [
            (AlertOwnerKind::Link, self.link_id),
            (AlertOwnerKind::Location, self.location_id),
            (AlertOwnerKind::Project, self.project_id),
        ];
        records
            .into_iter()
            .filter(|(_, id)| id.is_some())
            .map(|(kind, id)| AlertOwner { kind, id })
            .chain([AlertOwner::COMPANY])
    }
}
