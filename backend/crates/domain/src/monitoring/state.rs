//! Turning checks into a status.

use chrono::{DateTime, TimeDelta, Utc};

use super::{CheckResult, LONGEST_GAP_MINUTES, Limits, LinkStatus};

/// Checks in a row with the same result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Streak {
    /// Their result.
    pub result: CheckResult,
    /// How many there were.
    pub count: u32,
    /// When the first of them was made.
    pub since: DateTime<Utc>,
}

/// Where a link stands after its latest check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MonitorState {
    /// Its status. Empty before the first check.
    pub status: Option<LinkStatus>,
    /// Since when it has been like this.
    pub status_since: Option<DateTime<Utc>>,
    /// The latest checks in a row.
    pub streak: Option<Streak>,
    /// When it was last checked.
    pub last_checked_at: Option<DateTime<Utc>>,
}

/// What a check changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StateChange {
    /// The new state.
    pub state: MonitorState,
    /// Set if there were no checks for a while. The running period ends here, and
    /// a new one starts with this check.
    pub gap_from: Option<DateTime<Utc>>,
}

impl MonitorState {
    /// Applies a check.
    ///
    /// A link is down after enough failed checks in a row, and then counts as
    /// down since the first of them. One answer ends that. Between up and weak,
    /// it takes some checks in both directions, so that the status does not jump.
    pub fn after(self, result: CheckResult, limits: &Limits, at: DateTime<Utc>) -> StateChange {
        let gap_from = self
            .last_checked_at
            .filter(|last| at - *last > TimeDelta::minutes(LONGEST_GAP_MINUTES));
        // Checks from before a gap say nothing about now.
        let running = self.streak.filter(|_| gap_from.is_none());
        let streak = match running {
            Some(streak) if streak.result == result => Streak {
                count: streak.count.saturating_add(1),
                ..streak
            },
            _ => Streak {
                result,
                count: 1,
                since: at,
            },
        };
        let is_enough = |needed: u32| streak.count >= needed.max(1);
        let status = match (result, self.status) {
            (CheckResult::Failed, _) if is_enough(limits.down_after) => Some(LinkStatus::Down),
            // Not sure yet, so it stays what it was.
            (CheckResult::Failed, before) => before,
            (CheckResult::Bad, Some(LinkStatus::Down)) => Some(LinkStatus::Weak),
            (CheckResult::Bad, _) if is_enough(limits.weak_after) => Some(LinkStatus::Weak),
            (CheckResult::Bad, before) => before.or(Some(LinkStatus::Up)),
            (CheckResult::Good, Some(LinkStatus::Weak)) if !is_enough(limits.weak_after) => {
                Some(LinkStatus::Weak)
            }
            (CheckResult::Good, _) => Some(LinkStatus::Up),
        };
        let status_since = if status == self.status {
            self.status_since.filter(|_| status.is_some())
        } else {
            // Periods must not overlap, whatever the streak says.
            Some(streak.since.max(self.status_since.unwrap_or(streak.since)))
        };
        StateChange {
            state: Self {
                status,
                status_since,
                streak: Some(streak),
                last_checked_at: Some(at),
            },
            gap_from: gap_from.filter(|_| self.status.is_some()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use CheckResult::{Bad, Failed, Good};
    use LinkStatus::{Down, Up, Weak};

    const LIMITS: Limits = Limits {
        down_after: 3,
        weak_after: 2,
        latency_ms: None,
        loss_percent: None,
    };

    fn minute(number: i64) -> DateTime<Utc> {
        DateTime::UNIX_EPOCH + TimeDelta::minutes(number)
    }

    /// Applies one check each minute and returns the statuses on the way.
    fn run(results: &[CheckResult]) -> (Vec<Option<LinkStatus>>, MonitorState) {
        let mut state = MonitorState::default();
        let mut statuses = Vec::new();
        for (number, result) in (0..).zip(results) {
            state = state.after(*result, &LIMITS, minute(number)).state;
            statuses.push(state.status);
        }
        (statuses, state)
    }

    #[test]
    fn is_down_after_three_failed_checks_since_the_first() {
        let (statuses, state) = run(&[Good, Failed, Failed, Failed]);
        assert_eq!(statuses, [Some(Up), Some(Up), Some(Up), Some(Down)]);
        assert_eq!(state.status_since, Some(minute(1)));
    }

    #[test]
    fn a_link_that_never_answered_waits_and_is_then_down() {
        let (statuses, state) = run(&[Failed, Failed, Failed]);
        assert_eq!(statuses, [None, None, Some(Down)]);
        assert_eq!(state.status_since, Some(minute(0)));
    }

    #[test]
    fn one_answer_ends_an_outage() {
        let (statuses, state) = run(&[Failed, Failed, Failed, Bad]);
        assert_eq!(statuses.last(), Some(&Some(Weak)));
        assert_eq!(state.status_since, Some(minute(3)));
    }

    #[test]
    fn weak_takes_some_checks_both_ways() {
        let (statuses, _) = run(&[Good, Bad, Good, Bad, Bad, Good, Good]);
        let expected = [Up, Up, Up, Up, Weak, Weak, Up].map(Some);
        assert_eq!(statuses, expected);
    }

    #[test]
    fn checks_from_before_a_gap_do_not_count() {
        let (_, state) = run(&[Good, Failed, Failed]);
        let change = state.after(Failed, &LIMITS, minute(60));
        assert_eq!(change.gap_from, Some(minute(2)));
        assert_eq!(change.state.status, Some(Up));
        assert_eq!(change.state.streak.map(|streak| streak.count), Some(1));
    }
}
