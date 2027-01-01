//! Choosing links in live monitoring and its reports.

use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::stored_enum;

/// Limits which links are shown or counted. Empty fields do not limit anything.
#[derive(Debug, Clone, Default)]
pub struct MonitorFilter {
    /// Part of a code, circuit, IP address, location, city, project or ISP.
    pub search: Option<String>,
    /// Only links of this project.
    pub project_id: Option<Uuid>,
    /// Only links at this location.
    pub location_id: Option<Uuid>,
    /// Only links of this provider.
    pub isp_id: Option<Uuid>,
    /// Only links with this role, such as Primary.
    pub role_id: Option<Uuid>,
    /// Only links of this type, such as fibre.
    pub connection_type_id: Option<Uuid>,
    /// Only links in this state, as country and state code: IN-KL.
    pub region: Option<String>,
    /// Only links that this customer login can see.
    pub visible_to: Option<Uuid>,
}

stored_enum! {
    /// What the live view puts first.
    pub enum LiveSort {
        /// Links with problems, the newest problem first.
        Problems = "problems",
        /// Links that have had their status for the longest time.
        Duration = "duration",
        /// Highest latency in the latest check.
        Latency = "latency",
        /// Highest packet loss in the latest check.
        Loss = "loss",
        /// By project, location and code.
        Name = "name",
    }
}

/// One entry of a filter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct FilterChoice {
    /// What to filter by.
    pub value: String,
    /// What to show.
    pub label: String,
}

/// A location to filter by.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct LocationChoice {
    /// The location.
    pub id: Uuid,
    /// Its name, which is only unique within the project.
    pub name: String,
    /// Its project.
    pub project_id: Uuid,
}

/// What the links that a person can see may be filtered by. Lists only what at
/// least one of them has, sorted by name.
#[derive(Debug, Clone, Default, Serialize, ToSchema)]
pub struct MonitorFilterChoices {
    /// Projects.
    pub projects: Vec<FilterChoice>,
    /// Locations of all projects.
    pub locations: Vec<LocationChoice>,
    /// States, with values such as IN-KL.
    pub regions: Vec<FilterChoice>,
    /// Providers.
    pub isps: Vec<FilterChoice>,
    /// Roles at the location.
    pub roles: Vec<FilterChoice>,
    /// Connection types.
    pub connection_types: Vec<FilterChoice>,
}
