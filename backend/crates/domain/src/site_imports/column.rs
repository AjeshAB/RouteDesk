//! One column of the spreadsheet and how its cells are read.

use chrono::{Datelike, NaiveDate};
use serde_json::{Value, json};

use super::{Cell, choice::find_choice};

/// Ways of writing a day that are understood. Day before month, as in India and
/// most other countries.
const DATE_FORMATS: [&str; 6] = [
    "%d/%m/%Y", "%d-%m-%Y", "%d.%m.%Y", "%Y-%m-%d", "%d %b %Y", "%d-%b-%Y",
];

/// The record that a column belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportRecord {
    /// The location.
    Location,
    /// The link.
    Link,
}

/// What the cells of a column hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnKind {
    /// Text.
    Text,
    /// A number.
    Number,
    /// A number without decimals.
    WholeNumber,
    /// A day.
    Date,
    /// Yes or no.
    YesNo,
    /// One of the column's options.
    Choice,
}

/// One column.
#[derive(Debug, Clone)]
pub struct ImportColumn {
    /// The record it belongs to.
    pub record: ImportRecord,
    /// Stored name of the value.
    pub key: String,
    /// Name at the top of the column. Unique within the sheet.
    pub header: String,
    /// Heading that it stands under.
    pub group: String,
    /// What its cells hold.
    pub kind: ColumnKind,
    /// The values that can be picked. Empty if anything goes.
    pub options: Vec<String>,
    /// Whether the record cannot do without it.
    pub is_required: bool,
}

impl ImportColumn {
    /// Reads a cell. Returns `None` if nothing is filled in, and what is wrong
    /// if the cell does not fit the column.
    pub(super) fn read(&self, cell: &Cell) -> Result<Option<Value>, String> {
        match cell {
            Cell::Empty => return Ok(None),
            Cell::Broken => return Err("The formula in this cell does not work.".to_owned()),
            _ => {}
        }
        let value = match self.kind {
            ColumnKind::Text => Ok(json!(as_text(cell))),
            ColumnKind::Number => as_number(cell)
                .map(|number| json!(number))
                .ok_or("Enter a number."),
            ColumnKind::WholeNumber => as_number(cell)
                .and_then(as_whole)
                .map(|number| json!(number))
                .ok_or("Enter a whole number."),
            ColumnKind::Date => as_date(cell)
                .map(|date| json!(date))
                .ok_or("Enter a date such as 31/12/2027."),
            ColumnKind::YesNo => as_yes_no(cell)
                .map(|answer| json!(answer))
                .ok_or("Enter Yes or No."),
            ColumnKind::Choice => {
                return find_choice(&self.options, &as_text(cell)).map(|label| Some(json!(label)));
            }
        };
        value.map(Some).map_err(str::to_owned)
    }
}

/// The content of a cell as text, the way a person would write it.
fn as_text(cell: &Cell) -> String {
    match cell {
        Cell::Empty | Cell::Broken => String::new(),
        Cell::Text(text) => text.clone(),
        // Phone numbers and postal codes are often typed as numbers.
        Cell::Number(number) => number.to_string(),
        Cell::Date(date) => date.to_string(),
        Cell::YesNo(true) => "Yes".to_owned(),
        Cell::YesNo(false) => "No".to_owned(),
    }
}

fn as_number(cell: &Cell) -> Option<f64> {
    match cell {
        Cell::Number(number) => Some(*number),
        Cell::Text(text) => text.replace(',', "").parse().ok(),
        _ => None,
    }
    .filter(|number: &f64| number.is_finite())
}

/// The number if it has no decimals and fits.
fn as_whole(number: f64) -> Option<i32> {
    let fits = number.fract() == 0.0 && number.abs() <= f64::from(i32::MAX);
    #[expect(clippy::cast_possible_truncation, reason = "checked just before")]
    fits.then_some(number as i32)
}

fn as_date(cell: &Cell) -> Option<NaiveDate> {
    match cell {
        Cell::Date(date) => Some(*date),
        Cell::Text(text) => DATE_FORMATS
            .iter()
            .find_map(|format| NaiveDate::parse_from_str(text, format).ok()),
        _ => None,
    }
    // "1/2/27" would otherwise be a day in the first century.
    .filter(|date| (1900..=2200).contains(&date.year()))
}

fn as_yes_no(cell: &Cell) -> Option<bool> {
    match cell {
        Cell::YesNo(answer) => Some(*answer),
        Cell::Text(text) => match text.to_lowercase().as_str() {
            "yes" | "y" | "true" => Some(true),
            "no" | "n" | "false" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(kind: ColumnKind, cell: Cell) -> Result<Option<Value>, String> {
        ImportColumn {
            record: ImportRecord::Link,
            key: "key".to_owned(),
            header: "Header".to_owned(),
            group: "Group".to_owned(),
            kind,
            options: vec!["Fibre".to_owned(), "Copper".to_owned()],
            is_required: false,
        }
        .read(&cell)
    }

    #[test]
    fn reads_what_people_type() {
        let text = |value: &str| Cell::text(value);
        for (kind, cell, expected) in [
            (
                ColumnKind::Text,
                Cell::Number(9_876_543_210.0),
                json!("9876543210"),
            ),
            (ColumnKind::Number, text("1,000.5"), json!(1000.5)),
            (ColumnKind::WholeNumber, Cell::Number(100.0), json!(100)),
            (ColumnKind::Date, text("05/04/2027"), json!("2027-04-05")),
            (ColumnKind::Date, text("5-Apr-2027"), json!("2027-04-05")),
            (ColumnKind::Date, text("2027-04-05"), json!("2027-04-05")),
            (ColumnKind::YesNo, text("YES"), json!(true)),
            (ColumnKind::YesNo, Cell::YesNo(false), json!(false)),
            (ColumnKind::Choice, text("fibre"), json!("Fibre")),
        ] {
            assert_eq!(read(kind, cell.clone()), Ok(Some(expected)), "{cell:?}");
        }
        assert_eq!(read(ColumnKind::Date, text("  ")), Ok(None));
    }

    #[test]
    fn explains_what_does_not_fit() {
        for (kind, cell) in [
            (ColumnKind::Number, Cell::text("NaN")),
            (ColumnKind::WholeNumber, Cell::Number(99.5)),
            (ColumnKind::Date, Cell::text("31/02/2027")),
            (ColumnKind::Date, Cell::text("1/2/27")),
            // Day 46,000 or the number 46,000? Nobody can tell.
            (ColumnKind::Date, Cell::Number(46_000.0)),
            (ColumnKind::YesNo, Cell::text("maybe")),
            (ColumnKind::Choice, Cell::text("String")),
            (ColumnKind::Text, Cell::Broken),
        ] {
            assert!(read(kind, cell.clone()).is_err(), "{cell:?}");
        }
    }
}
