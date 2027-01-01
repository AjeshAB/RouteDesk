//! The hours in which people want to be told.

use chrono::{Datelike, NaiveDateTime, NaiveTime};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::shared::{Validator, stored_enum};

stored_enum! {
    /// What happens to an alert outside the window.
    pub enum OutsideWindow {
        /// It waits until the window opens.
        Hold = "hold",
        /// It is only listed in RouteDesk. No email goes out.
        Drop = "drop",
    }
}

/// Days and hours, in the time zone of the place that the alert is about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct AlertWindow {
    /// Days of the week, from 1 for Monday to 7 for Sunday.
    pub days: Vec<u32>,
    /// When it opens.
    pub from: NaiveTime,
    /// When it closes. Earlier than `from` if it goes on past midnight.
    pub to: NaiveTime,
    /// What happens to alerts at other times.
    pub outside: OutsideWindow,
}

impl AlertWindow {
    /// Sorts the days and checks the window.
    pub(super) fn checked(mut self, validator: &mut Validator) -> Self {
        self.days.sort_unstable();
        self.days.dedup();
        validator
            .check(
                "window_days",
                !self.days.is_empty() && self.days.iter().all(|day| (1..=7).contains(day)),
                "Choose at least one day.",
            )
            .check(
                "window_to",
                self.from != self.to,
                "The window must close at another time than it opens.",
            );
        self
    }

    /// Whether it is open at this local time.
    pub(super) fn is_open(&self, now: NaiveDateTime) -> bool {
        let today = now.weekday().number_from_monday();
        let yesterday = now.weekday().pred().number_from_monday();
        let time = now.time();
        if self.from < self.to {
            return self.days.contains(&today) && (self.from..self.to).contains(&time);
        }
        // A night belongs to the day on which it begins.
        (self.days.contains(&today) && time >= self.from)
            || (self.days.contains(&yesterday) && time < self.to)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(from: &str, to: &str) -> AlertWindow {
        AlertWindow {
            days: vec![1, 2, 3, 4, 5],
            from: from.parse().unwrap(),
            to: to.parse().unwrap(),
            outside: OutsideWindow::Hold,
        }
    }

    #[test]
    fn opens_on_its_days_and_hours() {
        let office = window("09:00:00", "18:00:00");
        // 1 January 2027 is a Friday.
        let is_open = |at: &str| office.is_open(at.parse().unwrap());
        assert!(is_open("2027-01-01T09:00:00"));
        assert!(!is_open("2027-01-01T18:00:00"));
        assert!(!is_open("2027-01-02T10:00:00"));
    }

    #[test]
    fn a_night_belongs_to_the_day_it_begins() {
        let night = window("22:00:00", "06:00:00");
        let is_open = |at: &str| night.is_open(at.parse().unwrap());
        assert!(is_open("2027-01-01T23:00:00"));
        assert!(is_open("2027-01-02T05:00:00"));
        assert!(!is_open("2027-01-02T23:00:00"));
        assert!(!is_open("2027-01-04T05:00:00"));
    }
}
