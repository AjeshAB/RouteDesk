//! How far analytics look back.

use chrono::{DateTime, TimeDelta, Utc};

use super::KEEP_CHECKS_DAYS;
use crate::shared::stored_enum;

stored_enum! {
    /// A time that analytics can cover, up to now.
    pub enum AnalyticsRange {
        /// The last 24 hours.
        Day = "day",
        /// The last 7 days.
        Week = "week",
        /// The last 30 days.
        Month = "month",
        /// The last 90 days.
        Quarter = "quarter",
        /// The last 365 days.
        Year = "year",
    }
}

impl AnalyticsRange {
    /// When it starts.
    pub fn start(self, now: DateTime<Utc>) -> DateTime<Utc> {
        now - TimeDelta::days(self.days())
    }

    /// Minutes that one point in a chart covers. Gives about 100 to 400 points.
    pub fn minutes_per_point(self) -> i32 {
        match self {
            Self::Day => 5,
            Self::Week => 60,
            Self::Month => 4 * 60,
            Self::Quarter | Self::Year => 24 * 60,
        }
    }

    /// Whether single checks are needed, because the summaries are too coarse.
    pub fn needs_single_checks(self) -> bool {
        self == Self::Day
    }

    /// Whether every single check in it is still there.
    pub fn has_all_checks(self) -> bool {
        self.days() <= i64::from(KEEP_CHECKS_DAYS)
    }

    fn days(self) -> i64 {
        match self {
            Self::Day => 1,
            Self::Week => 7,
            Self::Month => 30,
            Self::Quarter => 90,
            Self::Year => 365,
        }
    }
}
