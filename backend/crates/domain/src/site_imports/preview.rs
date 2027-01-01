//! What a person sees before they import.

use serde::Serialize;
use utoipa::ToSchema;

/// Most mistakes that are listed. Nobody fixes more in one go, and a wrong
/// column makes one for every row.
const MAX_LISTED: usize = 200;

/// How many records an import adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub struct ImportCounts {
    /// New locations.
    pub locations: usize,
    /// New links.
    pub links: usize,
}

/// Where the location of a row comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RowLocation {
    /// The row adds it.
    New,
    /// A row above adds it.
    SameFile,
    /// It was there before. Its own details do not change.
    Existing,
}

/// What one row does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ImportRow {
    /// Number of the row in the spreadsheet.
    pub row: u32,
    /// Name of the location.
    pub location_name: String,
    /// Where that location comes from.
    pub location: RowLocation,
    /// The link that it adds, such as "Jio (Primary)".
    pub link: Option<String>,
}

/// A mistake in a cell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ImportProblem {
    /// Number of the row in the spreadsheet.
    pub row: u32,
    /// Header of the column.
    pub column: String,
    /// What is wrong and what to do.
    pub message: String,
}

/// The outcome of checking a file. Nothing is saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ImportPreview {
    /// What would be added.
    pub counts: ImportCounts,
    /// What each row without mistakes does.
    pub rows: Vec<ImportRow>,
    /// The first mistakes. The file can be imported only if there are none.
    pub problems: Vec<ImportProblem>,
    /// How many mistakes there are in total.
    pub problem_count: usize,
    /// Headers of columns that RouteDesk does not know and leaves out.
    pub ignored_columns: Vec<String>,
}

impl ImportPreview {
    /// Puts the outcome together.
    pub(super) fn new(
        counts: ImportCounts,
        rows: Vec<ImportRow>,
        mut problems: Vec<ImportProblem>,
        ignored_columns: Vec<String>,
    ) -> Self {
        let problem_count = problems.len();
        problems.truncate(MAX_LISTED);
        Self {
            counts,
            rows,
            problems,
            problem_count,
            ignored_columns,
        }
    }
}
