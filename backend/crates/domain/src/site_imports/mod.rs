//! Importing locations and their links from a spreadsheet.
//!
//! Each row holds a location and one of its links. A second link of the same
//! location goes on a row of its own. [`ImportColumns`] says which columns there
//! are, following the field settings. [`plan_import`] turns rows into records
//! and lists every mistake. It stores nothing, so the preview and the import
//! itself cannot differ.

mod build_link;
mod build_location;
mod cell;
mod choice;
mod column;
mod columns;
mod plan;
mod preview;
mod reference;
mod row_values;

pub use cell::{Cell, Sheet, SheetRow};
pub use column::{ColumnKind, ImportColumn, ImportRecord};
pub use columns::ImportColumns;
pub use plan::{ImportPlan, PlannedLink, PlannedSite, plan_import};
pub use preview::{ImportCounts, ImportPreview, ImportProblem, ImportRow, RowLocation};
pub use reference::{ExistingSite, ImportReference};

/// Most rows that one file can hold. An import is one request, and each row takes
/// some twenty small queries, so more could run into the time limit of a proxy.
pub const MAX_ROWS: usize = 500;
/// Header of the one column that must be there.
pub const NAME_HEADER: &str = "Location name";
/// Name of the sheet that is read.
pub const SHEET_NAME: &str = "Sites";
