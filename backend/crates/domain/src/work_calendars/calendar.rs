//! A calendar of working hours.

use chrono::{NaiveDate, NaiveTime};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::{DomainError, Validator, tidy_required};

/// Most breaks and holidays that one calendar can hold.
const MAX_HOURS: usize = 50;
const MAX_HOLIDAYS: usize = 500;

/// A stretch of work on one day of the week. A lunch break makes two of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct WorkHours {
    /// Day of the week, from 1 for Monday to 7 for Sunday.
    pub weekday: u8,
    /// When work starts.
    #[schema(value_type = String, format = "time")]
    pub from: NaiveTime,
    /// When work ends. Midnight means the end of the day.
    #[schema(value_type = String, format = "time")]
    pub to: NaiveTime,
}

impl WorkHours {
    /// Whether it lasts until midnight, which is written as the start of a day.
    pub(super) fn ends_at_midnight(self) -> bool {
        self.to == NaiveTime::MIN
    }

    /// Whether it has any length.
    fn is_real(self) -> bool {
        (1..=7).contains(&self.weekday) && (self.ends_at_midnight() || self.from < self.to)
    }

    /// Whether both have a moment in common.
    fn overlaps(self, other: Self) -> bool {
        let starts_before_end = |one: Self, two: Self| two.ends_at_midnight() || one.from < two.to;
        self.weekday == other.weekday
            && starts_before_end(self, other)
            && starts_before_end(other, self)
    }
}

/// A day on which nobody works.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Holiday {
    /// The day.
    pub day: NaiveDate,
    /// What is celebrated.
    pub name: String,
}

/// When people work.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct WorkCalendar {
    /// Calendar id.
    pub id: Uuid,
    /// Everything that can change.
    #[serde(flatten)]
    pub input: WorkCalendarInput,
}

/// What an administrator enters for a calendar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct WorkCalendarInput {
    /// Unique name.
    pub name: String,
    /// Where the hours count, such as `Asia/Kolkata`.
    pub time_zone: String,
    /// Whether work goes on day and night, on every day.
    pub is_always: bool,
    /// Working hours, in order.
    #[serde(default)]
    pub hours: Vec<WorkHours>,
    /// Days off, in order.
    #[serde(default)]
    pub holidays: Vec<Holiday>,
}

impl WorkCalendarInput {
    /// Cleans and checks the input.
    pub fn checked(mut self) -> Result<Self, DomainError> {
        self.name = tidy_required(&self.name);
        self.hours.sort_by_key(|hours| (hours.weekday, hours.from));
        for holiday in &mut self.holidays {
            holiday.name = tidy_required(&holiday.name);
        }
        self.holidays.sort_by_key(|holiday| holiday.day);
        let overlap = self
            .hours
            .iter()
            .zip(self.hours.iter().skip(1))
            .any(|(one, next)| one.overlaps(*next));
        let repeats = self
            .holidays
            .iter()
            .zip(self.holidays.iter().skip(1))
            .any(|(one, next)| one.day == next.day);
        Validator::default()
            .text("name", &self.name, 60)
            .check(
                "time_zone",
                self.time_zone.parse::<Tz>().is_ok(),
                "Choose one of the options.",
            )
            .check(
                "hours",
                self.is_always || !self.hours.is_empty(),
                "Enter the hours of at least one day, or choose day and night.",
            )
            .check(
                "hours",
                self.hours.len() <= MAX_HOURS && self.hours.iter().all(|hours| hours.is_real()),
                "Work has to end after it starts.",
            )
            .check("hours", !overlap, "Hours of the same day must not overlap.")
            .check(
                "holidays",
                self.holidays.len() <= MAX_HOLIDAYS
                    && self.holidays.iter().all(|holiday| {
                        !holiday.name.is_empty() && holiday.name.chars().count() <= 100
                    }),
                "Give every holiday a name of up to 100 characters.",
            )
            .check("holidays", !repeats, "Enter each day only once.")
            .finish()?;
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn time(text: &str) -> NaiveTime {
        text.parse().unwrap()
    }

    fn input(hours: &[(u8, &str, &str)]) -> WorkCalendarInput {
        WorkCalendarInput {
            name: " Office ".to_owned(),
            time_zone: "Asia/Kolkata".to_owned(),
            is_always: false,
            hours: hours
                .iter()
                .map(|(weekday, from, to)| WorkHours {
                    weekday: *weekday,
                    from: time(from),
                    to: time(to),
                })
                .collect(),
            holidays: Vec::new(),
        }
    }

    #[test]
    fn hours_need_a_length_and_must_not_overlap() {
        let morning = (1, "09:00:00", "13:00:00");
        let is_fine = |hours: &[_]| input(hours).checked().is_ok();
        assert!(is_fine(&[(1, "14:00:00", "18:00:00"), morning]));
        assert!(is_fine(&[(1, "20:00:00", "00:00:00"), morning]));
        assert!(!is_fine(&[]));
        assert!(!is_fine(&[(1, "12:00:00", "18:00:00"), morning]));
        assert!(!is_fine(&[(1, "18:00:00", "09:00:00")]));
        assert!(!is_fine(&[(8, "09:00:00", "18:00:00")]));
    }

    #[test]
    fn a_time_zone_has_to_exist() {
        let mut wrong = input(&[(1, "09:00:00", "13:00:00")]);
        assert_eq!(wrong.clone().checked().unwrap().name, "Office");
        wrong.time_zone = "Kochi".to_owned();
        assert!(wrong.checked().is_err());
    }
}
