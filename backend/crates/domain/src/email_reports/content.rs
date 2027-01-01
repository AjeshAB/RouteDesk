//! What is in a report, before it is written as an email.

use chrono::NaiveDate;

/// Most rows of one list. An email is read quickly, and the page has the rest.
const MAX_ROWS: usize = 100;

/// A report, ready to be written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportContent {
    /// Title, which is also the subject of the email.
    pub title: String,
    /// A sentence or two about what it shows.
    pub intro: String,
    /// The most important numbers, each with its name.
    pub figures: Vec<(&'static str, ReportCell)>,
    /// The lists.
    pub tables: Vec<ReportTable>,
    /// Whether there is nothing that anybody has to know.
    pub is_empty: bool,
}

/// A list in a report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportTable {
    /// Its heading.
    pub title: &'static str,
    /// Names of the columns.
    pub columns: Vec<&'static str>,
    /// The first rows.
    pub rows: Vec<ReportRow>,
    /// Number of rows that were left out.
    pub left_out: usize,
    /// Page with all of them.
    pub path: &'static str,
}

/// A row of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportRow {
    /// One value for each column.
    pub cells: Vec<ReportCell>,
    /// Page of what it is about, to which the first value leads.
    pub path: Option<String>,
}

/// A value in a report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReportCell {
    /// Words.
    Text(String),
    /// A count.
    Number(i64),
    /// An amount in hundredths, with its currency code.
    Money(i64, String),
    /// A day.
    Day(NaiveDate),
}

impl ReportCell {
    /// Words that may be missing.
    pub(super) fn optional(text: Option<&str>) -> Self {
        Self::Text(text.unwrap_or_default().to_owned())
    }
}

impl ReportTable {
    /// Makes a list and leaves out what would be too much for an email. `total`
    /// counts all rows, also those that were not even loaded.
    pub(super) fn new(
        title: &'static str,
        columns: &[&'static str],
        mut rows: Vec<ReportRow>,
        total: usize,
        path: &'static str,
    ) -> Self {
        rows.truncate(MAX_ROWS);
        Self {
            title,
            columns: columns.to_vec(),
            left_out: total.saturating_sub(rows.len()),
            rows,
            path,
        }
    }
}

/// Adds up amounts by currency, in the order in which the currencies appear.
pub(super) fn sums_by_currency<'a>(
    amounts: impl Iterator<Item = (i64, &'a str)>,
) -> Vec<ReportCell> {
    let mut sums: Vec<(i64, &str)> = Vec::new();
    for (amount, currency) in amounts {
        match sums.iter_mut().find(|(_, known)| *known == currency) {
            Some((sum, _)) => *sum += amount,
            None => sums.push((amount, currency)),
        }
    }
    sums.into_iter()
        .map(|(sum, currency)| ReportCell::Money(sum, currency.to_owned()))
        .collect()
}
