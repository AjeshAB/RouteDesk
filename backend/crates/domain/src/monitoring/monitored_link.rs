//! Links as live monitoring shows them.

use std::net::IpAddr;

use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{Limits, LinkStatus, MonitorInput, MonitoringStatus};
use crate::{alerts::AlertTarget, fields::Details};

/// A link that has to be checked.
#[derive(Debug, Clone)]
pub struct MonitorTarget {
    /// The link with everything above it, which decides about its rules.
    pub target: AlertTarget,
    /// The link.
    pub link_id: Uuid,
    /// Where its pings go.
    pub address: IpAddr,
    /// Details, for what the ISP promised.
    pub details: Details,
}

/// A recent check in short, for the small bar next to a link.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RecentCheck {
    /// When it was made.
    pub checked_at: DateTime<Utc>,
    /// Average time of the answers. Empty if there were none.
    pub avg_ms: Option<f32>,
    /// Share of lost pings, in percent.
    pub loss_percent: f32,
}

/// A link with its latest check.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MonitoredLink {
    /// Link id.
    pub link_id: Uuid,
    /// Readable code, such as K-0001.
    pub code: String,
    /// Name of the provider.
    pub isp_name: String,
    /// Its role at the location, such as Primary.
    pub role_name: Option<String>,
    /// The project.
    pub project_id: Uuid,
    /// Name of the project.
    pub project_name: String,
    /// The location.
    pub location_id: Uuid,
    /// Name of the location.
    pub location_name: String,
    /// Where it stands.
    pub status: MonitoringStatus,
    /// Since when. Empty if it is not monitored or was not checked yet.
    pub status_since: Option<DateTime<Utc>>,
    /// Address that is pinged. Empty if none is known.
    pub address: Option<String>,
    /// When it was last checked.
    pub last_checked_at: Option<DateTime<Utc>>,
    /// When it last answered.
    pub last_replied_at: Option<DateTime<Utc>>,
    /// The latest checks, oldest first.
    pub recent: Vec<RecentCheck>,
}

/// Limits a list of monitored links. Empty fields do not limit anything.
#[derive(Debug, Clone, Default)]
pub struct MonitorFilter {
    /// Part of a code, circuit, IP address, location, project or ISP.
    pub search: Option<String>,
    /// Only links with this status.
    pub status: Option<MonitoringStatus>,
    /// Only links of this project.
    pub project_id: Option<Uuid>,
    /// Only links at this location.
    pub location_id: Option<Uuid>,
    /// Only links that this customer login can see.
    pub visible_to: Option<Uuid>,
}

/// How many links there are of each status.
#[derive(Debug, Clone, Default, Serialize, ToSchema)]
pub struct MonitorSummary {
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
    /// Latest check of any of them.
    pub last_checked_at: Option<DateTime<Utc>>,
    /// Whether checks have stopped although there are links to check, for
    /// example because the monitoring program is not running.
    pub is_stopped: bool,
}

/// How a link is monitored.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MonitoringDetails {
    /// What is set.
    pub settings: MonitorInput,
    /// Address that is pinged. Empty if none is known.
    pub address: Option<String>,
    /// Whether the link is live. Others are not checked.
    pub is_live: bool,
    /// Where it stands. Empty before the first check.
    pub status: Option<LinkStatus>,
    /// Since when.
    pub status_since: Option<DateTime<Utc>>,
    /// When it was last checked.
    pub last_checked_at: Option<DateTime<Utc>>,
    /// When it last answered.
    pub last_replied_at: Option<DateTime<Utc>>,
    /// When it counts as weak or down.
    pub limits: Limits,
}
