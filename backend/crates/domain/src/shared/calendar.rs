//! Calculating with calendar days.

use chrono::{Datelike, Days, NaiveDate};

/// The given day of a month that is `months` after the month of `date`.
///
/// Shorter months use their last day, and later months return to the wanted
/// day: 31 January is followed by 28 February and 31 March.
pub fn month_day(date: NaiveDate, months: i32, day: u32) -> NaiveDate {
    let index = date.year() * 12 + date.month0() as i32 + months;
    let (year, month) = (index.div_euclid(12), index.rem_euclid(12) as u32 + 1);
    (1..=day.clamp(1, 31))
        .rev()
        .find_map(|day| NaiveDate::from_ymd_opt(year, month, day))
        .unwrap_or(date)
}

/// The day that is `days` later.
pub fn add_days(date: NaiveDate, days: i64) -> NaiveDate {
    let shifted = if days >= 0 {
        date.checked_add_days(Days::new(days.unsigned_abs()))
    } else {
        date.checked_sub_days(Days::new(days.unsigned_abs()))
    };
    shifted.unwrap_or(date)
}

/// The financial year of a date, such as "26-27", or "2026" if years start in
/// January.
pub fn fiscal_year(date: NaiveDate, start_month: u32) -> String {
    if start_month <= 1 {
        return date.year().to_string();
    }
    let first = date.year() - i32::from(date.month() < start_month);
    format!(
        "{:02}-{:02}",
        first.rem_euclid(100),
        (first + 1).rem_euclid(100)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }

    #[test]
    fn short_months_use_their_last_day() {
        let start = day("2027-01-31");
        assert_eq!(month_day(start, 1, 31), day("2027-02-28"));
        assert_eq!(month_day(start, 2, 31), day("2027-03-31"));
        assert_eq!(month_day(start, 13, 31), day("2028-02-29"));
        assert_eq!(month_day(start, -1, 31), day("2026-12-31"));
    }

    #[test]
    fn the_indian_financial_year_starts_in_april() {
        assert_eq!(fiscal_year(day("2027-03-31"), 4), "26-27");
        assert_eq!(fiscal_year(day("2027-04-01"), 4), "27-28");
        assert_eq!(fiscal_year(day("2027-03-31"), 1), "2027");
    }
}
