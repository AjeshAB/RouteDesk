//! Project records.

use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    fields::{Details, RecordFields},
    shared::{DomainError, Validator, tidy_required},
};

/// Where a project stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    /// Being served.
    Active,
    /// Paused.
    OnHold,
    /// Ended.
    Closed,
}

impl ProjectStatus {
    /// The stored form.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::OnHold => "on_hold",
            Self::Closed => "closed",
        }
    }
}

impl FromStr for ProjectStatus {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        [Self::Active, Self::OnHold, Self::Closed]
            .into_iter()
            .find(|status| status.as_str() == value)
            .ok_or_else(|| format!("unknown project status {value:?}"))
    }
}

/// A customer.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Project {
    /// Project id.
    pub id: Uuid,
    /// Readable code, such as P-0001.
    pub code: String,
    /// Unique name.
    pub name: String,
    /// Where it stands.
    pub status: ProjectStatus,
    /// Optional details.
    pub details: Details,
    /// Number of locations.
    pub location_count: i64,
    /// Number of links at those locations.
    pub link_count: i64,
    /// When it was added.
    pub created_at: DateTime<Utc>,
}

/// Limits a list of projects. Empty fields do not limit anything.
#[derive(Debug, Clone, Default)]
pub struct ProjectFilter {
    /// Part of a name or code.
    pub search: Option<String>,
    /// Only projects with this status.
    pub status: Option<ProjectStatus>,
    /// Only projects linked to this customer login.
    pub visible_to: Option<Uuid>,
}

/// What a person enters for a project. Only the name is required.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ProjectInput {
    /// Unique name.
    pub name: String,
    /// Where it stands.
    pub status: ProjectStatus,
    /// Optional details.
    #[serde(default)]
    pub details: Details,
}

impl ProjectInput {
    /// Cleans and checks the input. `fields` are those of this kind of record.
    pub fn checked(self, fields: &RecordFields) -> Result<Self, DomainError> {
        let mut validator = Validator::default();
        let name = tidy_required(&self.name);
        validator.text("name", &name, 120);
        let details = self.details.checked(fields, &mut validator)?;
        validator.finish()?;
        Ok(Self {
            name,
            details,
            ..self
        })
    }
}
