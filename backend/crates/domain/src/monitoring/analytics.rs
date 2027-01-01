//! Figures about the past of a link.

use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{LinkStatus, Measurement, StatusTimes, Tally};
use crate::shared::stored_enum;

/// One check in the ping log.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct LinkCheck {
    /// When it was made.
    pub checked_at: DateTime<Utc>,
    /// Address that was pinged.
    pub address: String,
    /// Its pings.
    #[serde(flatten)]
    pub measurement: Measurement,
}

/// Figures of a link over a range of time.
#[derive(Debug, Clone, Default, PartialEq, Serialize, ToSchema)]
pub struct LinkTotals {
    /// Share of the monitored time in which the link was not down, in percent.
    /// Empty if it was never monitored.
    pub uptime_percent: Option<f64>,
    /// Seconds that were monitored.
    pub monitored_seconds: i64,
    /// Seconds in which the link was down.
    pub down_seconds: i64,
    /// Seconds in which it was weak.
    pub weak_seconds: i64,
    /// Times it was down.
    pub outages: i64,
    /// The longest of them, in seconds.
    pub longest_outage_seconds: i64,
    /// Checks made.
    pub checks: i64,
    /// Checks in which no ping was answered.
    pub failed_checks: i64,
    /// Pings sent.
    pub sent: i64,
    /// Pings answered.
    pub received: i64,
    /// Share of lost pings, in percent.
    pub loss_percent: Option<f64>,
    /// Average latency.
    pub avg_ms: Option<f64>,
    /// Fastest answer.
    pub min_ms: Option<f32>,
    /// Slowest answer.
    pub max_ms: Option<f32>,
    /// Average jitter.
    pub jitter_ms: Option<f64>,
}

impl LinkTotals {
    /// Combines the figures of the checks with those of the status.
    pub fn new(checks: &Tally, times: &StatusTimes) -> Self {
        Self {
            uptime_percent: times.uptime_percent(),
            monitored_seconds: times.monitored_seconds,
            down_seconds: times.down_seconds,
            weak_seconds: times.weak_seconds,
            outages: times.outages,
            longest_outage_seconds: times.longest_outage_seconds,
            checks: checks.checks,
            failed_checks: checks.failed_checks,
            sent: checks.sent,
            received: checks.received,
            loss_percent: checks.loss_percent(),
            avg_ms: checks.avg_ms(),
            min_ms: checks.min_ms,
            max_ms: checks.max_ms,
            jitter_ms: checks.jitter_ms(),
        }
    }
}

/// One point in the charts.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SeriesPoint {
    /// Start of the time it covers.
    pub at: DateTime<Utc>,
    /// Checks in it.
    pub checks: i64,
    /// Average latency. Empty if no ping was answered.
    pub avg_ms: Option<f64>,
    /// Fastest answer.
    pub min_ms: Option<f32>,
    /// Slowest answer.
    pub max_ms: Option<f32>,
    /// Average jitter.
    pub jitter_ms: Option<f64>,
    /// Share of lost pings, in percent.
    pub loss_percent: f64,
}

impl SeriesPoint {
    /// Works out the figures of a point.
    pub fn new(at: DateTime<Utc>, checks: &Tally) -> Self {
        Self {
            at,
            checks: checks.checks,
            avg_ms: checks.avg_ms(),
            min_ms: checks.min_ms,
            max_ms: checks.max_ms,
            jitter_ms: checks.jitter_ms(),
            loss_percent: checks.loss_percent().unwrap_or_default(),
        }
    }
}

/// Average figures for an hour of the day, which show when a link is busy.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct HourOfDay {
    /// The hour where the link is, from 0 to 23.
    pub hour: i32,
    /// Average latency.
    pub avg_ms: Option<f64>,
    /// Share of lost pings, in percent.
    pub loss_percent: f64,
}

/// A time in which a link had one status.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct StatusPeriod {
    /// The status.
    pub status: LinkStatus,
    /// When it began, which can be before the range.
    pub started_at: DateTime<Utc>,
    /// When it ended. Empty while it lasts.
    pub ended_at: Option<DateTime<Utc>>,
    /// How long it lasted, until the latest check if it still does.
    pub seconds: i64,
}

/// Everything about the past of one link.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct LinkAnalytics {
    /// Start of the range.
    pub from: DateTime<Utc>,
    /// End of the range.
    pub to: DateTime<Utc>,
    /// Time zone of the location, for the hours of the day.
    pub time_zone: String,
    /// Minutes that each point covers.
    pub minutes_per_point: i32,
    /// Figures for the whole range.
    pub totals: LinkTotals,
    /// Latency that 95 of 100 checks stayed below. Empty if single checks of a
    /// part of the range were removed already.
    pub p95_ms: Option<f64>,
    /// Uptime that the ISP promised, in percent.
    pub promised_uptime_percent: Option<f64>,
    /// Points for the charts, oldest first. Times without checks have none.
    pub points: Vec<SeriesPoint>,
    /// By hour of the day.
    pub hours: Vec<HourOfDay>,
    /// Changes between up, weak and down, oldest first.
    pub periods: Vec<StatusPeriod>,
}

stored_enum! {
    /// What a report puts first.
    pub enum ReportSort {
        /// Lowest uptime.
        Uptime = "uptime",
        /// Most outages.
        Outages = "outages",
        /// Highest latency.
        Latency = "latency",
        /// Highest packet loss.
        Loss = "loss",
    }
}

/// A link with its figures, for comparing links.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct LinkReportRow {
    /// Link id.
    pub link_id: Uuid,
    /// Readable code.
    pub code: String,
    /// Name of the provider.
    pub isp_name: String,
    /// Its role at the location.
    pub role_name: Option<String>,
    /// Name of the location.
    pub location_name: String,
    /// Name of the project.
    pub project_name: String,
    /// Its figures.
    #[serde(flatten)]
    pub totals: LinkTotals,
}
