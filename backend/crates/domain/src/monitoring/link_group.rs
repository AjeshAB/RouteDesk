//! Links added up by project, location or provider.

use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::LinkTotals;
use crate::shared::stored_enum;

stored_enum! {
    /// What links are grouped by.
    pub enum GroupBy {
        /// The project.
        Project = "project",
        /// The location.
        Location = "location",
        /// The provider.
        Isp = "isp",
    }
}

stored_enum! {
    /// Which group comes first.
    pub enum GroupSort {
        /// Most links down now, then most weak ones.
        Problems = "problems",
        /// Lowest uptime.
        Uptime = "uptime",
        /// Most outages.
        Outages = "outages",
        /// Highest latency.
        Latency = "latency",
        /// Highest packet loss.
        Loss = "loss",
        /// By name.
        Name = "name",
    }
}

/// Links that belong together: how many work now, and how well they did.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct LinkGroup {
    /// The project, location or provider.
    pub id: Uuid,
    /// Its name.
    pub name: String,
    /// Project of a location. Empty for other groups.
    pub project_name: Option<String>,
    /// Locations that the links are at.
    pub locations: i64,
    /// Links that do not answer.
    pub down: i64,
    /// Links that work badly.
    pub weak: i64,
    /// Links that work.
    pub up: i64,
    /// Links that will be checked soon for the first time.
    pub waiting: i64,
    /// Links that are not checked.
    pub unmonitored: i64,
    /// Figures of all its links together. The uptime is the average of the links,
    /// weighted by how long each was monitored.
    #[serde(flatten)]
    pub totals: LinkTotals,
}
