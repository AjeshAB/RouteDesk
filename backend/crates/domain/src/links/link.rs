//! Link records.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::Stage;
use crate::{
    fields::{Details, RecordFields},
    shared::{DomainError, Validator, tidy},
};

/// One internet connection at a location.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Link {
    /// Link id.
    pub id: Uuid,
    /// Readable code, such as K-0001.
    pub code: String,
    /// The project of its location.
    pub project_id: Uuid,
    /// Name of that project.
    pub project_name: String,
    /// The location it serves.
    pub location_id: Uuid,
    /// Name of that location.
    pub location_name: String,
    /// The provider.
    pub isp_id: Uuid,
    /// Name of the provider.
    pub isp_name: String,
    /// Its role at the location.
    pub role_id: Option<Uuid>,
    /// Name of that role, such as Primary.
    pub role_name: Option<String>,
    /// How it is delivered.
    pub connection_type_id: Option<Uuid>,
    /// Name of that type.
    pub connection_type_name: Option<String>,
    /// The provider's name for the line.
    pub circuit_id: Option<String>,
    /// Download speed of the plan, in Mbps.
    pub download_mbps: Option<i32>,
    /// Upload speed of the plan, in Mbps.
    pub upload_mbps: Option<i32>,
    /// Where it stands.
    pub stage: Stage,
    /// The day it went live.
    pub live_on: Option<NaiveDate>,
    /// The day it was terminated.
    pub terminated_on: Option<NaiveDate>,
    /// Optional details.
    pub details: Details,
    /// When it was added.
    pub created_at: DateTime<Utc>,
}

/// Limits a list of links. Empty fields do not limit anything.
#[derive(Debug, Clone, Default)]
pub struct LinkFilter {
    /// Part of a code, circuit, static IP address, location, project or ISP.
    pub search: Option<String>,
    /// Only links of this project.
    pub project_id: Option<Uuid>,
    /// Only links at this location.
    pub location_id: Option<Uuid>,
    /// Only links of this ISP.
    pub isp_id: Option<Uuid>,
    /// Only links at this stage.
    pub stage: Option<Stage>,
    /// Only links that this customer login can see.
    pub visible_to: Option<Uuid>,
}

/// A new link.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct NewLink {
    /// The location it serves, which never changes.
    pub location_id: Uuid,
    /// Whether the link works already. It then skips the installation stages.
    pub is_installed: bool,
    /// The day an installed link went live, if known.
    pub live_on: Option<NaiveDate>,
    /// Whether to raise a ticket that follows it until it is live.
    #[serde(default)]
    pub raise_ticket: bool,
    /// Its details.
    pub link: LinkInput,
}

/// Details of a link. Only the ISP is required.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct LinkInput {
    /// The provider.
    pub isp_id: Uuid,
    /// Its role at the location, from the list of link roles.
    pub role_id: Option<Uuid>,
    /// How it is delivered, from the list of connection types.
    pub connection_type_id: Option<Uuid>,
    /// The provider's name for the line.
    pub circuit_id: Option<String>,
    /// Download speed of the plan, in Mbps.
    pub download_mbps: Option<i32>,
    /// Upload speed of the plan, in Mbps.
    pub upload_mbps: Option<i32>,
    /// Optional details.
    #[serde(default)]
    pub details: Details,
}

/// Checks the day a link went live. It cannot be in the future.
pub fn check_live_on(live_on: Option<NaiveDate>, today: NaiveDate) -> Result<(), DomainError> {
    if live_on.is_some_and(|day| day > today) {
        return Err(DomainError::field("live_on", "This day is in the future."));
    }
    Ok(())
}

impl LinkInput {
    /// Cleans and checks the input. `fields` are those of this kind of record.
    pub fn checked(self, fields: &RecordFields) -> Result<Self, DomainError> {
        let mut validator = Validator::default();
        let input = Self {
            circuit_id: tidy(self.circuit_id),
            details: self.details.checked(fields, &mut validator)?,
            ..self
        };
        let is_speed = |value: Option<i32>| value.is_none_or(|mbps| mbps > 0);
        validator
            .optional_text("circuit_id", input.circuit_id.as_ref(), 120)
            .check(
                "download_mbps",
                is_speed(input.download_mbps),
                "Use a number above 0.",
            )
            .check(
                "upload_mbps",
                is_speed(input.upload_mbps),
                "Use a number above 0.",
            )
            .finish()?;
        Ok(input)
    }
}
