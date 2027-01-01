//! Where links are heading.
//!
//! Compares the last week of a link with the three weeks before it. What got
//! clearly worse is likely to go on, and what has been quiet is likely to stay
//! so. These are plain rules, so nothing leaves the server and everyone can see
//! why a link was named.

use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::monitoring::{StatusTimes, Tally};
use crate::shared::stored_enum;

/// Days that count as recent.
pub const RECENT_DAYS: i64 = 7;
/// Days before them, to compare with.
pub const EARLIER_DAYS: i64 = 21;

const DAY: i64 = 24 * 60 * 60;
/// A link needs this much monitored time on both sides, or the comparison would
/// be about chance.
const LEAST_RECENT: i64 = 3 * DAY;
const LEAST_EARLIER: i64 = 7 * DAY;

/// From when on a figure is bad enough to mention, and how much it must have
/// grown.
struct Threshold {
    least: f64,
    least_growth: f64,
    factor: f64,
}

/// Percent of the time down: 0.5% are 50 minutes a week.
const DOWN: Threshold = Threshold {
    least: 0.5,
    least_growth: 0.25,
    factor: 2.0,
};
/// Percent of pings lost.
const LOSS: Threshold = Threshold {
    least: 1.0,
    least_growth: 0.5,
    factor: 2.0,
};
/// Milliseconds.
const LATENCY: Threshold = Threshold {
    least: 30.0,
    least_growth: 20.0,
    factor: 1.5,
};

/// A link counts as steady if it stayed below these in both times, in percent.
const STEADY_DOWN: f64 = 0.05;
const STEADY_LOSS: f64 = 0.5;

stored_enum! {
    /// What is likely to happen with a link.
    pub enum Outlook {
        /// It is getting worse.
        AtRisk = "at_risk",
        /// It is recovering.
        Improving = "improving",
        /// It had no trouble, and none is in sight.
        Steady = "steady",
    }
}

stored_enum! {
    /// The figure that changed.
    pub enum OutlookReason {
        /// Share of the time down, in percent.
        Downtime = "downtime",
        /// Share of lost pings, in percent.
        Loss = "loss",
        /// Milliseconds until an answer.
        Latency = "latency",
    }
}

/// What is worth knowing about the future of a link.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct Insight {
    /// The link.
    pub link_id: Uuid,
    /// What is likely to happen.
    pub outlook: Outlook,
    /// What it follows from. Empty for a steady link.
    pub reason: Option<OutlookReason>,
    /// This figure in the three weeks before. Empty for a steady link.
    pub before: Option<f64>,
    /// This figure in the last week. Empty for a steady link.
    pub now: Option<f64>,
    /// Times it was down in the last week.
    pub outages: i64,
    /// Seconds it will be down in the next week if it goes on like this. Only
    /// for links at risk because of their downtime.
    pub expected_down_seconds: Option<i64>,
}

/// What is known about a link, for its outlook.
#[derive(Debug, Clone, Copy)]
pub struct LinkPast {
    /// The link.
    pub link_id: Uuid,
    /// Checks of the last week.
    pub recent: Tally,
    /// Status in the last week.
    pub recent_times: StatusTimes,
    /// Checks of the three weeks before.
    pub earlier: Tally,
    /// Status in the three weeks before.
    pub earlier_times: StatusTimes,
}

/// Lists what is worth saying: risks first, the longest downtime on top, then
/// what is improving, then what is steady.
pub fn find_insights(links: &[LinkPast]) -> Vec<Insight> {
    let mut insights: Vec<_> = links.iter().filter_map(LinkPast::insight).collect();
    insights.sort_by(|a, b| {
        let order = |insight: &Insight| (insight.outlook as u8, insight.reason.map(|r| r as u8));
        let size = |insight: &Insight| match insight.outlook {
            Outlook::Improving => insight.before,
            _ => insight.now,
        };
        order(a).cmp(&order(b)).then_with(|| {
            size(b)
                .unwrap_or_default()
                .total_cmp(&size(a).unwrap_or_default())
        })
    });
    insights
}

impl LinkPast {
    fn insight(&self) -> Option<Insight> {
        if self.recent_times.monitored_seconds < LEAST_RECENT
            || self.earlier_times.monitored_seconds < LEAST_EARLIER
        {
            return None;
        }
        let down = |times: &StatusTimes| times.uptime_percent().map(|uptime| 100.0 - uptime);
        let figures = [
            (
                OutlookReason::Downtime,
                DOWN,
                down(&self.earlier_times)?,
                down(&self.recent_times)?,
            ),
            (
                OutlookReason::Loss,
                LOSS,
                self.earlier.loss_percent()?,
                self.recent.loss_percent()?,
            ),
            (
                OutlookReason::Latency,
                LATENCY,
                // A link that never answered has no latency, and is down anyway.
                self.earlier.avg_ms().unwrap_or_default(),
                self.recent.avg_ms().unwrap_or_default(),
            ),
        ];
        let insight = |outlook, reason, before, now| Insight {
            link_id: self.link_id,
            outlook,
            reason,
            before,
            now,
            outages: self.recent_times.outages,
            expected_down_seconds: None,
        };
        for (reason, threshold, before, now) in &figures {
            if threshold.is_clear_rise(*before, *now) {
                let found = insight(Outlook::AtRisk, Some(*reason), Some(*before), Some(*now));
                return Some(Insight {
                    expected_down_seconds: (*reason == OutlookReason::Downtime)
                        .then(|| self.downtime_of_next_week()),
                    ..found
                });
            }
        }
        for (reason, threshold, before, now) in &figures {
            if threshold.is_clear_rise(*now, *before) {
                let (before, now) = (Some(*before), Some(*now));
                return Some(insight(Outlook::Improving, Some(*reason), before, now));
            }
        }
        let [
            (_, _, down_before, down_now),
            (_, _, loss_before, loss_now),
            _,
        ] = figures;
        (down_before.max(down_now) < STEADY_DOWN && loss_before.max(loss_now) < STEADY_LOSS)
            .then(|| insight(Outlook::Steady, None, None, None))
    }

    /// The share of the last week, for a whole week.
    fn downtime_of_next_week(&self) -> i64 {
        self.recent_times.down_seconds * (RECENT_DAYS * DAY) / self.recent_times.monitored_seconds
    }
}

impl Threshold {
    fn is_clear_rise(&self, from: f64, to: f64) -> bool {
        to >= self.least && to - from >= self.least_growth && to >= from * self.factor
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Downtime in minutes, lost pings of 1,000, and latency.
    type Week = (i64, i64, f64);

    fn past(earlier: Week, recent: Week) -> LinkPast {
        let times = |days: i64, (minutes, ..): Week| StatusTimes {
            monitored_seconds: days * DAY,
            down_seconds: minutes * 60,
            outages: i64::from(minutes > 0),
            ..StatusTimes::default()
        };
        #[expect(clippy::cast_precision_loss, reason = "small numbers")]
        let checks = |(_, lost, latency): Week| Tally {
            sent: 1000,
            received: 1000 - lost,
            latency_sum_ms: latency * (1000 - lost) as f64,
            ..Tally::default()
        };
        LinkPast {
            link_id: Uuid::nil(),
            recent: checks(recent),
            recent_times: times(RECENT_DAYS, recent),
            earlier: checks(earlier),
            earlier_times: times(EARLIER_DAYS, earlier),
        }
    }

    fn outlook(earlier: Week, recent: Week) -> Option<(Outlook, Option<OutlookReason>)> {
        find_insights(&[past(earlier, recent)])
            .first()
            .map(|insight| (insight.outlook, insight.reason))
    }

    #[test]
    fn names_what_got_clearly_worse_or_better() {
        use {Outlook::*, OutlookReason::*};
        let fine = (0, 0, 10.0);
        for (earlier, recent, expected) in [
            (fine, (120, 0, 10.0), Some((AtRisk, Some(Downtime)))),
            (fine, (0, 20, 10.0), Some((AtRisk, Some(Loss)))),
            (fine, (0, 0, 45.0), Some((AtRisk, Some(Latency)))),
            // Downtime counts most.
            (fine, (120, 20, 90.0), Some((AtRisk, Some(Downtime)))),
            ((600, 0, 10.0), fine, Some((Improving, Some(Downtime)))),
            (fine, fine, Some((Steady, None))),
            // Always been like this, or too little to matter.
            ((900, 0, 10.0), (300, 0, 10.0), None),
            (fine, (20, 0, 10.0), None),
            (fine, (0, 0, 25.0), Some((Steady, None))),
        ] {
            assert_eq!(outlook(earlier, recent), expected, "{earlier:?} {recent:?}");
        }
    }

    #[test]
    fn expects_the_next_week_to_be_like_the_last() {
        let mut link = past((0, 0, 10.0), (120, 0, 10.0));
        assert_eq!(
            find_insights(&[link])[0].expected_down_seconds,
            Some(120 * 60)
        );
        link.recent_times.monitored_seconds /= 2;
        assert_eq!(
            find_insights(&[link])[0].expected_down_seconds,
            Some(240 * 60)
        );
    }

    #[test]
    fn says_nothing_about_links_that_are_new() {
        let mut link = past((0, 0, 10.0), (120, 0, 10.0));
        link.earlier_times.monitored_seconds = LEAST_EARLIER - 1;
        assert!(find_insights(&[link]).is_empty());
    }

    #[test]
    fn the_worst_comes_first() {
        let fine = (0, 0, 10.0);
        let links = [
            past(fine, fine),
            past((600, 0, 10.0), fine),
            past(fine, (0, 30, 10.0)),
            past(fine, (100, 0, 10.0)),
            past(fine, (200, 0, 10.0)),
        ];
        let found: Vec<_> = find_insights(&links)
            .iter()
            .map(|insight| (insight.outlook, insight.expected_down_seconds))
            .collect();
        assert_eq!(
            found,
            [
                (Outlook::AtRisk, Some(200 * 60)),
                (Outlook::AtRisk, Some(100 * 60)),
                (Outlook::AtRisk, None),
                (Outlook::Improving, None),
                (Outlook::Steady, None),
            ]
        );
    }
}
