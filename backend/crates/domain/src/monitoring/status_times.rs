//! How long a link was up, weak or down.

use chrono::{DateTime, Utc};

use super::{LinkStatus, StatusPeriod};

/// Seconds of each status in a range of time.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StatusTimes {
    /// All of them.
    pub monitored_seconds: i64,
    /// Down.
    pub down_seconds: i64,
    /// Weak.
    pub weak_seconds: i64,
    /// Times it was down.
    pub outages: i64,
    /// The longest of them.
    pub longest_outage_seconds: i64,
}

impl StatusTimes {
    /// Adds up periods, counting only what lies after `from`.
    pub fn since(from: DateTime<Utc>, periods: &[StatusPeriod]) -> Self {
        let mut times = Self::default();
        for period in periods {
            let before = (from - period.started_at).num_seconds().max(0);
            let seconds = (period.seconds - before).max(0);
            times.monitored_seconds += seconds;
            match period.status {
                LinkStatus::Up => {}
                LinkStatus::Weak => times.weak_seconds += seconds,
                LinkStatus::Down => {
                    times.down_seconds += seconds;
                    times.outages += 1;
                    times.longest_outage_seconds = times.longest_outage_seconds.max(seconds);
                }
            }
        }
        times
    }

    /// Share of the monitored time in which the link was not down, in percent.
    pub fn uptime_percent(&self) -> Option<f64> {
        #[expect(clippy::cast_precision_loss, reason = "far below 2^52 seconds")]
        (self.monitored_seconds > 0).then(|| {
            let up = self.monitored_seconds - self.down_seconds;
            up as f64 * 100.0 / self.monitored_seconds as f64
        })
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;

    #[test]
    fn counts_only_what_lies_in_the_range() {
        let start = DateTime::UNIX_EPOCH;
        let period = |status, from: i64, seconds| StatusPeriod {
            status,
            started_at: start + TimeDelta::seconds(from),
            ended_at: None,
            seconds,
        };
        let periods = [
            period(LinkStatus::Down, 0, 100),
            period(LinkStatus::Weak, 100, 50),
            period(LinkStatus::Up, 150, 250),
        ];
        let times = StatusTimes::since(start + TimeDelta::seconds(60), &periods);
        assert_eq!((times.down_seconds, times.weak_seconds), (40, 50));
        assert_eq!((times.outages, times.longest_outage_seconds), (1, 40));
        assert_eq!(times.monitored_seconds, 340);
        let uptime = times.uptime_percent().unwrap();
        assert!((uptime - 88.235).abs() < 0.001, "{uptime}");
        assert_eq!(StatusTimes::default().uptime_percent(), None);
    }
}
