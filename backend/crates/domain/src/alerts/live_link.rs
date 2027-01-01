//! A monitored link, as alerts look at it.

use chrono::{DateTime, TimeDelta, Utc};

use super::{AlertTarget, AlertWords};
use crate::monitoring::LinkStatus;

/// A link that is being monitored, with its recent outages.
#[derive(Debug, Clone)]
pub struct LiveLink {
    /// The link with its location and project.
    pub target: AlertTarget,
    /// Names for the message. `what` is filled in by the event.
    pub words: AlertWords,
    /// Where it is, which decides what time it is.
    pub time_zone: String,
    /// Minutes that the time there is ahead of UTC.
    pub utc_offset_minutes: i32,
    /// Whether the location should normally run on it.
    pub is_primary: bool,
    /// Where it stands.
    pub status: LinkStatus,
    /// Since when.
    pub status_since: DateTime<Utc>,
    /// Latency and packet loss of the latest check.
    pub latest: Option<(Option<f32>, f32)>,
    /// Outages of the last week and longer ones that ended today, oldest first:
    /// beginning, and end unless it lasts.
    pub outages: Vec<(DateTime<Utc>, Option<DateTime<Utc>>)>,
}

impl LiveLink {
    /// Whether it does not answer.
    pub(super) fn is_down(&self) -> bool {
        self.status == LinkStatus::Down
    }

    /// Whether its status has lasted at least so many minutes.
    pub(super) fn has_lasted(&self, minutes: Option<u32>, now: DateTime<Utc>) -> bool {
        now - self.status_since >= TimeDelta::minutes(minutes.unwrap_or(0).into())
    }

    /// Writes a time as people there read it: "1 Jan 2027, 2:05 PM".
    pub(super) fn local_time(&self, at: DateTime<Utc>) -> String {
        local_time(at, self.utc_offset_minutes)
    }
}

/// Writes a time for people whose clock is so many minutes ahead of UTC.
pub(super) fn local_time(at: DateTime<Utc>, utc_offset_minutes: i32) -> String {
    let local = at.naive_utc() + TimeDelta::minutes(utc_offset_minutes.into());
    local.format("%-d %b %Y, %-I:%M %p").to_string()
}
