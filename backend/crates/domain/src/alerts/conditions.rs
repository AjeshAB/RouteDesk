//! How bad or how near something has to be before people are told.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::AlertEvent;
use crate::shared::{Validator, stored_enum};

/// Most days that one list can hold.
const MAX_DAYS: usize = 10;

stored_enum! {
    /// Something that can be set about an event.
    pub enum AlertCondition {
        /// Failed or bad checks in a row.
        Checks = "checks",
        /// Minutes that it lasts, or in which drops are counted.
        Minutes = "minutes",
        /// Slowest answer that is still fine.
        LatencyMs = "latency_ms",
        /// Share of lost packets that is still fine.
        LossPercent = "loss_percent",
        /// Times that a link went down.
        Drops = "drops",
        /// Days after the promised date.
        DaysLate = "days_late",
        /// Days before a date. One message for each.
        DaysBefore = "days_before",
        /// Days after a date. One message for each.
        DaysAfter = "days_after",
    }
}

/// The values of an event's conditions. Others are left empty.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(default)]
pub struct AlertConditions {
    /// Failed or bad checks in a row.
    pub checks: Option<u32>,
    /// Minutes that it lasts, or in which drops are counted.
    pub minutes: Option<u32>,
    /// Slowest answer that is still fine, in milliseconds.
    pub latency_ms: Option<u32>,
    /// Share of lost packets that is still fine, in percent.
    pub loss_percent: Option<u32>,
    /// Times that a link went down.
    pub drops: Option<u32>,
    /// Days after the promised date.
    pub days_late: Option<u32>,
    /// Days before a date, largest first.
    pub days_before: Vec<u32>,
    /// Days after a date, smallest first.
    pub days_after: Vec<u32>,
}

impl AlertConditions {
    /// Keeps what belongs to the event, and checks that it makes sense.
    pub(super) fn checked(self, event: AlertEvent, validator: &mut Validator) -> Self {
        let conditions = event.info().conditions;
        let has = |condition| conditions.contains(&condition);
        let number = |condition, value: Option<u32>| value.filter(|_| has(condition));
        let days = |condition, mut list: Vec<u32>| {
            list.sort_unstable();
            list.dedup();
            if has(condition) { list } else { Vec::new() }
        };
        let mut kept = Self {
            checks: number(AlertCondition::Checks, self.checks),
            minutes: number(AlertCondition::Minutes, self.minutes),
            latency_ms: number(AlertCondition::LatencyMs, self.latency_ms),
            loss_percent: number(AlertCondition::LossPercent, self.loss_percent),
            drops: number(AlertCondition::Drops, self.drops),
            days_late: number(AlertCondition::DaysLate, self.days_late),
            days_before: days(AlertCondition::DaysBefore, self.days_before),
            days_after: days(AlertCondition::DaysAfter, self.days_after),
        };
        kept.days_before.reverse();

        // At least one of the two limits of a weak link is needed, not both.
        let is_weak = event == AlertEvent::LinkWeak;
        for (condition, value, smallest, largest) in [
            (AlertCondition::Checks, kept.checks, 1, 100),
            (AlertCondition::Minutes, kept.minutes, 0, 10_080),
            (AlertCondition::LatencyMs, kept.latency_ms, 1, 60_000),
            (AlertCondition::LossPercent, kept.loss_percent, 1, 100),
            (AlertCondition::Drops, kept.drops, 2, 1000),
            (AlertCondition::DaysLate, kept.days_late, 1, 365),
        ] {
            let is_optional = !has(condition)
                || is_weak
                    && matches!(
                        condition,
                        AlertCondition::LatencyMs | AlertCondition::LossPercent
                    );
            validator.check(
                condition.as_str(),
                value.map_or(is_optional, |value| (smallest..=largest).contains(&value)),
                &format!("Use a number from {smallest} to {largest}."),
            );
        }
        for (condition, list) in [
            (AlertCondition::DaysBefore, &kept.days_before),
            (AlertCondition::DaysAfter, &kept.days_after),
        ] {
            validator.check(
                condition.as_str(),
                list.len() <= MAX_DAYS && list.iter().all(|days| *days <= 365),
                &format!("Use at most {MAX_DAYS} numbers from 0 to 365."),
            );
        }
        validator
            .check(
                "latency_ms",
                !is_weak || kept.latency_ms.is_some() || kept.loss_percent.is_some(),
                "Set a limit for latency, packet loss or both.",
            )
            .check(
                "days_before",
                !has(AlertCondition::DaysBefore)
                    || !(kept.days_before.is_empty() && kept.days_after.is_empty()),
                "Enter at least one number of days.",
            );
        kept
    }

    /// The day on the lists that was reached, if any: for a date in 5 days and
    /// `[30, 7]`, this is 7. Someone who enters a date late gets one message, not
    /// one for each day that went by.
    pub(super) fn day_reached(&self, days_left: i64) -> Option<i64> {
        if days_left >= 0 {
            let days = self.days_before.iter().map(|days| i64::from(*days));
            return days.filter(|days| *days >= days_left).min();
        }
        let days = self.days_after.iter().map(|days| i64::from(*days));
        days.filter(|days| *days > 0 && *days <= -days_left)
            .max()
            .map(|days| -days)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checked(event: AlertEvent, conditions: AlertConditions) -> Result<AlertConditions, ()> {
        let mut validator = Validator::default();
        let conditions = conditions.checked(event, &mut validator);
        validator.finish().map(|()| conditions).map_err(drop)
    }

    #[test]
    fn keeps_only_what_the_event_uses() {
        let conditions = AlertConditions {
            checks: Some(3),
            drops: Some(5),
            days_before: vec![7],
            ..AlertConditions::default()
        };
        let kept = checked(AlertEvent::LinkDown, conditions).unwrap();
        assert_eq!((kept.checks, kept.drops), (Some(3), None));
        assert!(kept.days_before.is_empty());
    }

    #[test]
    fn a_weak_link_needs_one_limit() {
        let none = AlertConditions {
            checks: Some(3),
            ..AlertConditions::default()
        };
        let loss = AlertConditions {
            loss_percent: Some(5),
            ..none.clone()
        };
        assert!(checked(AlertEvent::LinkWeak, none).is_err());
        assert!(checked(AlertEvent::LinkWeak, loss).is_ok());
    }

    #[test]
    fn finds_the_nearest_day_that_was_reached() {
        let conditions = AlertConditions {
            days_before: vec![30, 7],
            days_after: vec![1, 7, 15],
            ..AlertConditions::default()
        };
        let reached = |days_left| conditions.day_reached(days_left);
        assert_eq!(reached(31), None);
        assert_eq!(reached(30), Some(30));
        assert_eq!(reached(8), Some(30));
        assert_eq!(reached(0), Some(7));
        assert_eq!(reached(-1), Some(-1));
        assert_eq!(reached(-14), Some(-7));
        assert_eq!(reached(-400), Some(-15));
    }
}
