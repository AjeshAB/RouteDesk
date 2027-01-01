//! The days that a report looks back on.

use chrono::NaiveDate;

/// Days from the first to the last, both included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReportPeriod {
    /// First day.
    pub from: NaiveDate,
    /// Last day.
    pub to: NaiveDate,
}

impl ReportPeriod {
    /// The days in words, such as "on 3 Jan 2027".
    pub fn in_words(self) -> String {
        let day = |day: NaiveDate| day.format("%-d %b %Y").to_string();
        if self.from == self.to {
            format!("on {}", day(self.from))
        } else {
            format!("from {} to {}", day(self.from), day(self.to))
        }
    }
}
