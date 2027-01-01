//! What a spreadsheet holds, independent of the file format.

use chrono::NaiveDate;

/// The value of one cell.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Cell {
    /// Nothing, or only spaces.
    #[default]
    Empty,
    /// Text without spaces around it.
    Text(String),
    /// A number.
    Number(f64),
    /// A day.
    Date(NaiveDate),
    /// A tick or `TRUE`.
    YesNo(bool),
    /// A formula that failed, such as `#REF!`.
    Broken,
}

impl Cell {
    /// Text as a cell. Blank text is an empty cell.
    pub fn text(value: &str) -> Self {
        match value.trim() {
            "" => Self::Empty,
            text => Self::Text(text.to_owned()),
        }
    }

    /// Whether nothing is filled in.
    pub fn is_empty(&self) -> bool {
        *self == Self::Empty
    }
}

/// One row below the header.
#[derive(Debug, Clone, PartialEq)]
pub struct SheetRow {
    /// Number of the row as the spreadsheet program shows it.
    pub number: u32,
    /// Its cells, in the order of the headers. May be shorter.
    pub cells: Vec<Cell>,
}

/// The sheet that holds the locations.
#[derive(Debug, Clone, PartialEq)]
pub struct Sheet {
    /// Column names. Empty for a column without one.
    pub headers: Vec<String>,
    /// Rows that are not blank.
    pub rows: Vec<SheetRow>,
}
