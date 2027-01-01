//! Sites and their links as they are now.

use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::monitoring::{MonitorSummary, MonitoringStatus};

/// Everything on the dashboard that changes from minute to minute.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CustomerDashboard {
    /// How many links there are of each status.
    pub summary: MonitorSummary,
    /// The customer's sites, by project and name.
    pub sites: Vec<DashboardSite>,
}

/// A site on the map.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct DashboardSite {
    /// The location.
    pub id: Uuid,
    /// Readable code, such as L-0001.
    pub code: String,
    /// Its name.
    pub name: String,
    /// Name of its project.
    pub project_name: String,
    /// Street and house.
    pub address: Option<String>,
    /// City.
    pub city: Option<String>,
    /// Name of the state.
    pub region_name: Option<String>,
    /// Country, such as IN.
    pub country_code: String,
    /// Where it is, if somebody entered it.
    pub latitude: Option<f64>,
    /// Where it is, if somebody entered it.
    pub longitude: Option<f64>,
    /// Where the site as a whole stands.
    pub status: MonitoringStatus,
    /// Its links, without those that ended.
    pub links: Vec<DashboardLink>,
}

/// A link with its latest check.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct DashboardLink {
    /// The link.
    pub id: Uuid,
    /// Readable code, such as K-0001.
    pub code: String,
    /// Name of the provider.
    pub isp_name: String,
    /// Its role at the site, such as Primary.
    pub role_name: Option<String>,
    /// Where it stands.
    pub status: MonitoringStatus,
    /// Since when. Empty if it is not monitored or was not checked yet.
    pub status_since: Option<DateTime<Utc>>,
    /// When it last answered.
    pub last_replied_at: Option<DateTime<Utc>>,
    /// Static IP address that is pinged.
    pub address: Option<String>,
    /// Speed that was ordered.
    pub download_mbps: Option<i32>,
    /// Speed that was ordered.
    pub upload_mbps: Option<i32>,
    /// Average latency in the latest check. Empty if nothing was answered.
    pub avg_ms: Option<f32>,
    /// Share of lost pings in the latest check, in percent.
    pub loss_percent: Option<f32>,
}

/// Where a site stands, from the links that are monitored there.
///
/// It is down only when none of them works. With one link down and another one
/// working it is weak, because people there are still online.
pub fn site_status(links: &[MonitoringStatus]) -> MonitoringStatus {
    use MonitoringStatus::{Down, Unmonitored, Up, Waiting, Weak};
    let has = |status| links.contains(&status);
    let has_problem = has(Down) || has(Weak);
    match (has_problem, has(Up) || has(Weak)) {
        (true, true) => Weak,
        (true, false) => Down,
        (false, true) => Up,
        (false, false) if has(Waiting) => Waiting,
        (false, false) => Unmonitored,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_site_is_down_only_when_no_link_works() {
        use MonitoringStatus::{Down, Unmonitored, Up, Waiting, Weak};
        for (links, expected) in [
            (vec![Down], Down),
            (vec![Down, Unmonitored], Down),
            (vec![Down, Up], Weak),
            (vec![Down, Weak], Weak),
            (vec![Weak, Up], Weak),
            (vec![Up, Waiting], Up),
            (vec![Waiting, Unmonitored], Waiting),
            (vec![], Unmonitored),
        ] {
            assert_eq!(site_status(&links), expected, "{links:?}");
        }
    }
}
