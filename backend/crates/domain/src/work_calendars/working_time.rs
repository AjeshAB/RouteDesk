//! Counting time during working hours only.

use chrono::{DateTime, Datelike, Days, NaiveDate, NaiveDateTime, TimeDelta, TimeZone, Utc};
use chrono_tz::Tz;

use super::WorkCalendar;

/// How far ahead to look for working hours before giving up.
const MAX_DAYS: u64 = 3660;

impl WorkCalendar {
    /// The moment at which so much working time has gone by. Empty if that takes
    /// longer than anyone plans ahead.
    pub fn add(&self, from: DateTime<Utc>, length: TimeDelta) -> Option<DateTime<Utc>> {
        if self.input.is_always {
            return from.checked_add_signed(length);
        }
        let mut left = length;
        for distance in 0..MAX_DAYS {
            let day = self.day_of(from).checked_add_days(Days::new(distance))?;
            for (start, end) in self.shifts(day) {
                let start = start.max(from);
                if end <= start {
                    continue;
                }
                if end - start >= left {
                    return Some(start + left);
                }
                left -= end - start;
            }
        }
        None
    }

    /// How much working time lies between two moments.
    pub fn between(&self, from: DateTime<Utc>, to: DateTime<Utc>) -> TimeDelta {
        if to <= from {
            return TimeDelta::zero();
        }
        if self.input.is_always {
            return to - from;
        }
        let last = self.day_of(to);
        self.day_of(from)
            .iter_days()
            .take_while(|day| *day <= last)
            .flat_map(|day| self.shifts(day))
            .map(|(start, end)| (end.min(to) - start.max(from)).max(TimeDelta::zero()))
            .sum()
    }

    /// The time zone. It was checked when it was entered.
    fn zone(&self) -> Tz {
        self.input.time_zone.parse().unwrap_or(Tz::UTC)
    }

    fn day_of(&self, moment: DateTime<Utc>) -> NaiveDate {
        moment.with_timezone(&self.zone()).date_naive()
    }

    /// When people work on a day, in order.
    fn shifts(&self, day: NaiveDate) -> Vec<(DateTime<Utc>, DateTime<Utc>)> {
        if self.input.holidays.iter().any(|holiday| holiday.day == day) {
            return Vec::new();
        }
        let weekday = day.weekday().number_from_monday();
        self.input
            .hours
            .iter()
            .filter(|hours| u32::from(hours.weekday) == weekday)
            .map(|hours| {
                let last_day = if hours.ends_at_midnight() {
                    day + Days::new(1)
                } else {
                    day
                };
                (
                    self.moment(day.and_time(hours.from)),
                    self.moment(last_day.and_time(hours.to)),
                )
            })
            .collect()
    }

    /// What a clock on the wall there means. An hour that is skipped when the
    /// clocks go forward counts as the one after it.
    fn moment(&self, local: NaiveDateTime) -> DateTime<Utc> {
        let zone = self.zone();
        let found = zone.from_local_datetime(&local).earliest();
        let later = || {
            zone.from_local_datetime(&(local + TimeDelta::hours(1)))
                .earliest()
        };
        found
            .or_else(later)
            .map_or_else(|| local.and_utc(), |moment| moment.to_utc())
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::work_calendars::{Holiday, WorkCalendarInput, WorkHours};

    /// Monday to Friday from 9 to 18 in India, without 26 January 2027.
    fn office() -> WorkCalendar {
        let hours = (1..=5).map(|weekday| WorkHours {
            weekday,
            from: "09:00:00".parse().unwrap(),
            to: "18:00:00".parse().unwrap(),
        });
        WorkCalendar {
            id: Uuid::nil(),
            input: WorkCalendarInput {
                name: "Office".to_owned(),
                time_zone: "Asia/Kolkata".to_owned(),
                is_always: false,
                hours: hours.collect(),
                holidays: vec![Holiday {
                    day: "2027-01-26".parse().unwrap(),
                    name: "Republic Day".to_owned(),
                }],
            },
        }
    }

    fn at(text: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(&format!("{text}:00+05:30"))
            .unwrap()
            .to_utc()
    }

    #[test]
    fn nights_weekends_and_holidays_do_not_count() {
        let office = office();
        let add = |from, hours| office.add(at(from), TimeDelta::hours(hours)).unwrap();
        assert_eq!(add("2027-01-20T10:00", 2), at("2027-01-20T12:00"));
        // Friday evening to Monday morning.
        assert_eq!(add("2027-01-22T17:00", 2), at("2027-01-25T10:00"));
        // Over the holiday on Tuesday.
        assert_eq!(add("2027-01-25T17:00", 2), at("2027-01-27T10:00"));
        // Work that arrives at night starts in the morning.
        assert_eq!(add("2027-01-20T23:00", 1), at("2027-01-21T10:00"));
    }

    #[test]
    fn counting_is_the_reverse_of_adding() {
        let office = office();
        for (from, hours) in [("2027-01-20T10:00", 2), ("2027-01-22T17:00", 30)] {
            let length = TimeDelta::hours(hours);
            let end = office.add(at(from), length).unwrap();
            assert_eq!(office.between(at(from), end), length);
        }
        let weekend = office.between(at("2027-01-23T08:00"), at("2027-01-24T20:00"));
        assert_eq!(weekend, TimeDelta::zero());
    }

    #[test]
    fn day_and_night_counts_everything() {
        let mut always = office();
        always.input.is_always = true;
        let (from, to) = (at("2027-01-22T17:00"), at("2027-01-26T17:00"));
        assert_eq!(always.add(from, to - from), Some(to));
        assert_eq!(always.between(from, to), TimeDelta::days(4));
    }

    #[test]
    fn a_shift_can_last_until_midnight() {
        let mut late = office();
        for hours in &mut late.input.hours {
            hours.to = "00:00:00".parse().unwrap();
        }
        let end = late.add(at("2027-01-20T23:00"), TimeDelta::hours(2));
        assert_eq!(end, Some(at("2027-01-21T10:00")));
    }
}
