//! Reading a filled-in spreadsheet.

use std::io::Cursor;

use calamine::{DataRef, ExcelDateTime, Reader, Xlsx, XlsxError};
use domain::{
    shared::DomainError,
    site_imports::{Cell, NAME_HEADER, SHEET_NAME, Sheet, SheetRow},
};

use super::archive_size::is_reasonable_size;

/// Rows and columns beyond these are not looked at. A stray cell far outside
/// must not cost memory for everything in between.
const MAX_ROW: u32 = 20_000;
const MAX_COLUMN: u32 = 1_000;
/// The header is in one of the first rows. The template has headings above it.
const HEADER_ROWS: usize = 5;
/// Cells kept in memory at most, counting the empty ones that fill each row up
/// to its last value. A real file of the largest allowed size needs a small
/// part of this, but one stray value far to the right on thousands of rows
/// would otherwise fill the server's memory before the row limit is checked.
const MAX_CELLS: usize = 250_000;

/// Reads the sheet with the locations from an `.xlsx` file.
///
/// That is the sheet called "Sites", or else the first one. Fails with a
/// message for the person who chose the file.
pub fn read_site_import(file: &[u8]) -> Result<Sheet, DomainError> {
    if !is_reasonable_size(file).map_err(|_| unreadable())? {
        return Err(too_large());
    }
    let rows = read_rows(file)?;
    let Some(header_at) = rows.iter().take(HEADER_ROWS).position(is_header) else {
        return Err(problem(format!(
            "The file has no column named “{NAME_HEADER}”. Start from the template."
        )));
    };
    let headers = rows[header_at].cells.iter().map(header_text).collect();
    Ok(Sheet {
        headers,
        rows: rows.into_iter().skip(header_at + 1).collect(),
    })
}

/// Reads all rows that hold anything.
fn read_rows(file: &[u8]) -> Result<Vec<SheetRow>, DomainError> {
    read_cells(file)
        .map_err(|_| unreadable())?
        .ok_or_else(too_large)
}

/// Reads the rows, or gives `None` when they would take more than
/// [`MAX_CELLS`] cells.
fn read_cells(file: &[u8]) -> Result<Option<Vec<SheetRow>>, XlsxError> {
    let mut workbook: Xlsx<_> = Xlsx::new(Cursor::new(file))?;
    let names = workbook.sheet_names();
    let name = names
        .iter()
        .find(|name| *name == SHEET_NAME)
        .or(names.first())
        .cloned()
        .unwrap_or_default();
    let mut reader = workbook.worksheet_cells_reader(&name)?;
    let mut rows: Vec<SheetRow> = Vec::new();
    let mut kept_cells = 0_usize;
    while let Some(cell) = reader.next_cell()? {
        let (row, column) = cell.get_position();
        let value = cell_from(cell.get_value());
        if value.is_empty() || row >= MAX_ROW || column >= MAX_COLUMN {
            continue;
        }
        let number = row + 1;
        if rows.last().is_none_or(|last| last.number != number) {
            rows.push(SheetRow {
                number,
                cells: Vec::new(),
            });
        }
        if let Some(last) = rows.last_mut() {
            let column = column as usize;
            if last.cells.len() <= column {
                kept_cells += column + 1 - last.cells.len();
                if kept_cells > MAX_CELLS {
                    return Ok(None);
                }
                last.cells.resize(column + 1, Cell::Empty);
            }
            last.cells[column] = value;
        }
    }
    Ok(Some(rows))
}

fn is_header(row: &SheetRow) -> bool {
    row.cells
        .iter()
        .any(|cell| header_text(cell).trim().eq_ignore_ascii_case(NAME_HEADER))
}

fn header_text(cell: &Cell) -> String {
    match cell {
        Cell::Text(text) => text.clone(),
        Cell::Number(number) => number.to_string(),
        _ => String::new(),
    }
}

/// Translates a cell of the file format.
fn cell_from(value: &DataRef) -> Cell {
    match value {
        DataRef::Empty => Cell::Empty,
        #[expect(
            clippy::cast_precision_loss,
            reason = "the format stores such numbers as floats"
        )]
        DataRef::Int(number) => Cell::Number(*number as f64),
        DataRef::Float(number) => Cell::Number(*number),
        DataRef::String(text) | DataRef::DurationIso(text) => Cell::text(text),
        DataRef::SharedString(text) => Cell::text(text),
        DataRef::Bool(answer) => Cell::YesNo(*answer),
        DataRef::DateTime(moment) => cell_from_moment(moment),
        // "2027-04-05T00:00:00"
        DataRef::DateTimeIso(text) => match text.get(..10).and_then(|date| date.parse().ok()) {
            Some(date) => Cell::Date(date),
            None => Cell::text(text),
        },
        DataRef::Error(_) => Cell::Broken,
    }
}

/// Spreadsheets store a time of day as a part of day zero.
fn cell_from_moment(moment: &ExcelDateTime) -> Cell {
    match moment.as_datetime() {
        Some(time) if moment.as_f64() < 1.0 => Cell::Text(time.format("%H:%M").to_string()),
        Some(time) => Cell::Date(time.date()),
        None => Cell::Broken,
    }
}

fn too_large() -> DomainError {
    problem("This file is too large. Split it into several files.")
}

fn unreadable() -> DomainError {
    problem("This file could not be read. Save it as an Excel workbook (.xlsx) without a password.")
}

fn problem(message: impl Into<String>) -> DomainError {
    DomainError::field("file", message)
}
