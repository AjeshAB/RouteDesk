//! Turning rows into records, and finding every mistake.

mod planner;
#[cfg(test)]
mod tests;

use chrono::NaiveDate;
use uuid::Uuid;

use self::planner::Planner;
use super::{
    ImportColumn, ImportColumns, ImportPreview, ImportRecord, ImportReference, MAX_ROWS,
    NAME_HEADER, Sheet,
};
use crate::{links::LinkInput, locations::LocationInput, shared::DomainError};

/// A link to add.
#[derive(Debug, Clone)]
pub struct PlannedLink {
    /// Whether it works already.
    pub is_installed: bool,
    /// The day it went live, if known.
    pub live_on: Option<NaiveDate>,
    /// What to call it in the preview.
    pub(super) label: String,
    /// Its details.
    pub link: LinkInput,
}

/// A location with the links to add to it.
#[derive(Debug, Clone)]
pub struct PlannedSite {
    /// Id of a location that is there already.
    pub existing_id: Option<Uuid>,
    /// The location to add, if it is new.
    pub location: Option<LocationInput>,
    /// Its new links.
    pub links: Vec<PlannedLink>,
}

/// What a file would do.
#[derive(Debug, Clone)]
pub struct ImportPlan {
    /// Everything to add. Only complete if the preview has no problems.
    pub sites: Vec<PlannedSite>,
    /// What to show.
    pub preview: ImportPreview,
}

/// Works out what a sheet adds and what is wrong with it. Fails only if the
/// sheet as a whole makes no sense.
pub fn plan_import(sheet: &Sheet, reference: &ImportReference) -> Result<ImportPlan, DomainError> {
    let columns = ImportColumns::new(reference);
    let (known, ignored) = match_headers(&sheet.headers, &columns)?;
    let mut planner = Planner::new(&columns, reference);
    let rows = sheet.rows.iter().filter(|row| {
        known
            .iter()
            .any(|(index, _)| row.cells.get(*index).is_some_and(|cell| !cell.is_empty()))
    });
    let mut count = 0;
    for row in rows {
        count += 1;
        if count > MAX_ROWS {
            return Err(file_error(format!(
                "The file has more than {MAX_ROWS} rows. Split it into several files."
            )));
        }
        planner.add_row(row, &known);
    }
    if count == 0 {
        return Err(file_error(
            "The file has no locations. Fill in at least one row below the headers.",
        ));
    }
    Ok(planner.finish(ignored))
}

/// A column with its place in the sheet.
type PlacedColumn<'a> = (usize, &'a ImportColumn);

/// Finds out which column is where. Also returns the headers that are unknown.
fn match_headers<'a>(
    headers: &[String],
    columns: &'a ImportColumns,
) -> Result<(Vec<PlacedColumn<'a>>, Vec<String>), DomainError> {
    let mut known: Vec<PlacedColumn> = Vec::new();
    let mut ignored = Vec::new();
    for (index, header) in headers.iter().enumerate() {
        let Some(column) = columns.by_header(header) else {
            if !header.trim().is_empty() {
                ignored.push(header.trim().to_owned());
            }
            continue;
        };
        if known.iter().any(|(_, other)| other.header == column.header) {
            return Err(file_error(format!(
                "The file has two columns named “{}”. Remove one of them.",
                column.header
            )));
        }
        known.push((index, column));
    }
    let has_name = known
        .iter()
        .any(|(_, column)| column.record == ImportRecord::Location && column.key == "name");
    if !has_name {
        return Err(file_error(format!(
            "The file has no column named “{NAME_HEADER}”. Start from the template."
        )));
    }
    Ok((known, ignored))
}

/// A problem with the file as a whole.
fn file_error(message: impl Into<String>) -> DomainError {
    DomainError::field("file", message)
}
