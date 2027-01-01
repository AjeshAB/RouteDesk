//! What the NOC wall shows.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    monitoring::{MonitoredLink, MonitoringStatus},
    shared::stored_enum,
};

stored_enum! {
    /// Which problems the wall shows. Empty means both.
    pub enum WallStatus {
        /// Links that do not answer.
        Down = "down",
        /// Links that work badly.
        Weak = "weak",
    }
}

impl WallStatus {
    /// The same status as live monitoring names it.
    pub fn monitoring(self) -> MonitoringStatus {
        match self {
            Self::Down => MonitoringStatus::Down,
            Self::Weak => MonitoringStatus::Weak,
        }
    }
}

stored_enum! {
    /// What the wall puts first. Down links always come before weak ones.
    pub enum WallSort {
        /// The problem that has lasted longest, because someone is waiting for it.
        Longest = "longest",
        /// The newest problem, to see what just happened.
        Newest = "newest",
        /// By project, location and code.
        Name = "name",
    }
}

/// The open ticket about a link, so that nobody raises a second one.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct WallTicket {
    /// Ticket id.
    pub id: Uuid,
    /// Readable code, such as T-1001.
    pub code: String,
    /// What it is about.
    pub subject: String,
    /// Name of its status.
    pub status_name: String,
    /// Colour of its status.
    pub status_colour: String,
}

/// A link on the wall.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct WallLink {
    /// The link as live monitoring shows it.
    pub link: MonitoredLink,
    /// Whether another link at the same location works, so the site is on its
    /// backup and not cut off.
    pub location_works: bool,
    /// The open ticket about the link, the one about this outage first. Empty
    /// if there is none, or the person may not see tickets.
    pub ticket: Option<WallTicket>,
}

/// The whole board.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct NocWall {
    /// Links that are down, within the filters.
    pub down: i64,
    /// Links that are weak, within the filters.
    pub weak: i64,
    /// Locations where no link works.
    pub locations_down: i64,
    /// Locations with a link down that run on another one.
    pub locations_on_backup: i64,
    /// Links that are up, for the sense of scale.
    pub up: i64,
    /// Latest check of any link.
    pub last_checked_at: Option<DateTime<Utc>>,
    /// Whether checks have stopped, so the board may be out of date.
    pub is_stopped: bool,
    /// The links, down ones first. At most [`super::MAX_WALL_LINKS`].
    pub links: Vec<WallLink>,
    /// Whether there were more links than the board lists.
    pub is_cut: bool,
}

/// Counts the locations that are cut off and those on their backup, from the
/// links that are down. A location counts once, however many of its links are
/// down.
pub fn count_locations(links: &[WallLink]) -> (i64, i64) {
    let mut works_by_location: BTreeMap<Uuid, bool> = BTreeMap::new();
    for link in links
        .iter()
        .filter(|link| link.link.status == MonitoringStatus::Down)
    {
        let works = works_by_location
            .entry(link.link.location_id)
            .or_insert(false);
        *works |= link.location_works;
    }
    let on_backup = works_by_location.values().filter(|works| **works).count();
    let down = works_by_location.len() - on_backup;
    (
        i64::try_from(down).unwrap_or(i64::MAX),
        i64::try_from(on_backup).unwrap_or(i64::MAX),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(location: u128, status: MonitoringStatus, location_works: bool) -> WallLink {
        WallLink {
            link: MonitoredLink {
                link_id: Uuid::now_v7(),
                code: "K-0001".to_owned(),
                isp_name: "Example ISP".to_owned(),
                role_name: None,
                project_id: Uuid::nil(),
                project_name: "Acme".to_owned(),
                location_id: Uuid::from_u128(location),
                location_name: "Kochi".to_owned(),
                status,
                status_since: None,
                address: None,
                last_checked_at: None,
                last_replied_at: None,
                recent: Vec::new(),
            },
            location_works,
            ticket: None,
        }
    }

    #[test]
    fn a_location_counts_once_and_weak_links_do_not_cut_it_off() {
        use MonitoringStatus::{Down, Weak};
        let links = [
            // Both links of location 1 are down.
            link(1, Down, false),
            link(1, Down, false),
            // Location 2 runs on a link that is not on the wall.
            link(2, Down, true),
            // Location 3 has one link down and one weak, which still works.
            link(3, Down, true),
            link(3, Weak, true),
            // A weak link alone cuts nothing off.
            link(4, Weak, false),
        ];
        assert_eq!(count_locations(&links), (1, 2));
        assert_eq!(count_locations(&[]), (0, 0));
    }

    #[test]
    fn the_wall_statuses_are_those_of_live_monitoring() {
        assert_eq!(WallStatus::Down.monitoring(), MonitoringStatus::Down);
        assert_eq!(WallStatus::Weak.monitoring(), MonitoringStatus::Weak);
    }
}
