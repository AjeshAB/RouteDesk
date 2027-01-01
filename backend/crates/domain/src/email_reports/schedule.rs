//! When a report goes out.

use chrono::{Datelike, Days, NaiveDate, NaiveDateTime, NaiveTime};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::ReportPeriod;
use crate::shared::{Validator, stored_enum};

stored_enum! {
    /// How often a report goes out.
    pub enum ReportFrequency {
        /// On some or all days of the week.
        Daily = "daily",
        /// On one day of the week.
        Weekly = "weekly",
        /// On one day of the month.
        Monthly = "monthly",
    }
}

/// The days and the time at which a report goes out, where our company is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ReportSchedule {
    /// How often.
    pub frequency: ReportFrequency,
    /// Days of the week, from 1 for Monday to 7 for Sunday. One for a weekly report.
    pub weekdays: Vec<u32>,
    /// Day of the month for a monthly report. Up to 28, which every month has.
    pub month_day: u32,
    /// Time of the day.
    pub at: NaiveTime,
}

/// Most days between two reports.
const LONGEST_GAP: u64 = 31;

impl ReportSchedule {
    /// Sorts the days and checks the schedule.
    pub(super) fn checked(mut self, validator: &mut Validator) -> Self {
        self.weekdays.sort_unstable();
        self.weekdays.dedup();
        let are_days = self.weekdays.iter().all(|day| (1..=7).contains(day));
        let (has_days, message) = match self.frequency {
            ReportFrequency::Daily => (!self.weekdays.is_empty(), "Choose at least one day."),
            ReportFrequency::Weekly => (self.weekdays.len() == 1, "Choose one day."),
            ReportFrequency::Monthly => (true, ""),
        };
        validator
            .check(
                "weekdays",
                are_days && has_days,
                if has_days {
                    "Choose days of the week."
                } else {
                    message
                },
            )
            .check(
                "month_day",
                (1..=28).contains(&self.month_day),
                "Enter a day from 1 to 28.",
            );
        self
    }

    /// Whether it goes out on this day.
    fn runs_on(&self, day: NaiveDate) -> bool {
        match self.frequency {
            ReportFrequency::Daily | ReportFrequency::Weekly => {
                self.weekdays.contains(&day.weekday().number_from_monday())
            }
            ReportFrequency::Monthly => day.day() == self.month_day,
        }
    }

    /// The last time at which it should have gone out, by the local time.
    pub fn last_time(&self, now: NaiveDateTime) -> Option<NaiveDateTime> {
        (0..=LONGEST_GAP)
            .filter_map(|days| now.date().checked_sub_days(Days::new(days)))
            .filter(|day| self.runs_on(*day))
            .map(|day| day.and_time(self.at))
            .find(|time| *time <= now)
    }

    /// The next time at which it goes out, by the local time.
    pub fn next_time(&self, now: NaiveDateTime) -> Option<NaiveDateTime> {
        (0..=LONGEST_GAP)
            .filter_map(|days| now.date().checked_add_days(Days::new(days)))
            .filter(|day| self.runs_on(*day))
            .map(|day| day.and_time(self.at))
            .find(|time| *time > now)
    }

    /// The days that a report of this day looks back on: from the day of the report
    /// before until yesterday. So nothing is left out after a free Sunday.
    pub fn period(&self, day: NaiveDate) -> ReportPeriod {
        let yesterday = day.pred_opt().unwrap_or(day);
        let from = (1..=LONGEST_GAP)
            .filter_map(|days| day.checked_sub_days(Days::new(days)))
            .find(|day| self.runs_on(*day))
            .unwrap_or(yesterday);
        ReportPeriod {
            from,
            to: yesterday,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn schedule(frequency: ReportFrequency, weekdays: &[u32]) -> ReportSchedule {
        ReportSchedule {
            frequency,
            weekdays: weekdays.to_vec(),
            month_day: 1,
            at: "09:00:00".parse().unwrap(),
        }
    }

    fn time(text: &str) -> NaiveDateTime {
        text.parse().unwrap()
    }

    fn days(period: ReportPeriod) -> (String, String) {
        (period.from.to_string(), period.to.to_string())
    }

    #[test]
    fn finds_the_last_and_the_next_time() {
        // 1 January 2027 is a Friday.
        let office = schedule(ReportFrequency::Daily, &[1, 2, 3, 4, 5]);
        let early = time("2027-01-01T08:59:00");
        assert_eq!(office.last_time(early), Some(time("2026-12-31T09:00:00")));
        assert_eq!(office.next_time(early), Some(time("2027-01-01T09:00:00")));
        let sharp = time("2027-01-01T09:00:00");
        assert_eq!(office.last_time(sharp), Some(sharp));
        assert_eq!(office.next_time(sharp), Some(time("2027-01-04T09:00:00")));
        let monthly = schedule(ReportFrequency::Monthly, &[]);
        let end = time("2027-01-31T10:00:00");
        assert_eq!(monthly.last_time(end), Some(sharp));
        assert_eq!(monthly.next_time(end), Some(time("2027-02-01T09:00:00")));
    }

    #[test]
    fn looks_back_to_the_report_before() {
        let monday = "2027-01-04".parse().unwrap();
        let text = |from: &str, to: &str| (from.to_owned(), to.to_owned());
        let daily = schedule(ReportFrequency::Daily, &[1, 2, 3, 4, 5, 6]);
        assert_eq!(days(daily.period(monday)), text("2027-01-02", "2027-01-03"));
        let weekly = schedule(ReportFrequency::Weekly, &[1]);
        assert_eq!(
            days(weekly.period(monday)),
            text("2026-12-28", "2027-01-03")
        );
        let monthly = schedule(ReportFrequency::Monthly, &[]);
        let first = "2027-03-01".parse().unwrap();
        assert_eq!(
            days(monthly.period(first)),
            text("2027-02-01", "2027-02-28")
        );
    }

    #[test]
    fn a_weekly_report_has_one_day() {
        let is_fine = |schedule: ReportSchedule| {
            let mut validator = Validator::default();
            schedule.checked(&mut validator);
            validator.finish().is_ok()
        };
        assert!(is_fine(schedule(ReportFrequency::Weekly, &[1])));
        assert!(!is_fine(schedule(ReportFrequency::Weekly, &[1, 2])));
        assert!(!is_fine(schedule(ReportFrequency::Daily, &[])));
        assert!(!is_fine(schedule(ReportFrequency::Daily, &[8])));
        assert!(is_fine(schedule(ReportFrequency::Monthly, &[])));
    }
}
