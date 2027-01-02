//! Live monitoring: pinging the static IP address of every live link.
//!
//! Each check sends [`PINGS_PER_CHECK`] pings. A [`Measurement`] holds the
//! answers, [`Limits`] say what is still fine, and [`MonitorState`] turns checks
//! in a row into a [`LinkStatus`].

mod address;
mod analytics;
mod limits;
mod link_group;
mod measurement;
mod monitor_filter;
mod monitor_input;
mod monitored_link;
mod ping_rate;
mod range;
mod state;
mod status;
mod status_times;
mod tally;

pub use address::{first_static_address, is_pingable};
pub use analytics::{
    HourOfDay, LinkAnalytics, LinkCheck, LinkReportRow, LinkTotals, ReportSort, SeriesPoint,
    StatusPeriod,
};
pub use limits::Limits;
pub use link_group::{GroupBy, GroupSort, LinkGroup};
pub use measurement::Measurement;
pub use monitor_filter::{
    FilterChoice, LiveSort, LocationChoice, MonitorFilter, MonitorFilterChoices,
};
pub use monitor_input::MonitorInput;
pub use monitored_link::{
    MonitorSummary, MonitorTarget, MonitoredLink, MonitoringDetails, RecentCheck,
};
pub use ping_rate::{PingRate, PingRateError};
pub use range::AnalyticsRange;
pub use state::{MonitorState, StateChange, Streak};
pub use status::{CheckResult, LinkStatus, MonitoringStatus};
pub use status_times::StatusTimes;
pub use tally::Tally;

/// Pings in one check. Ten tell a loss of 10% from none, and take 5 seconds.
pub const PINGS_PER_CHECK: u16 = 10;
/// Seconds from one check of a link to the next.
pub const CHECK_EVERY_SECONDS: u32 = 60;
/// Minutes without a check after which the time in between counts as not
/// monitored, instead of as whatever the link was before.
pub const LONGEST_GAP_MINUTES: i64 = 5;
/// Days for which every single check is kept. Summaries stay.
pub const KEEP_CHECKS_DAYS: i32 = 30;
