//! Importing locations and links from a spreadsheet.

mod get_import_template;
mod import_sites;
mod preview_import;

use axum::extract::DefaultBodyLimit;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// Largest file. A full one takes far less.
const MAX_FILE_BYTES: usize = 2 * 1024 * 1024;
/// Content type of an `.xlsx` file.
const XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_import_template::get_import_template))
        .routes(routes!(preview_import::preview_import))
        .routes(routes!(import_sites::import_sites))
        .layer(DefaultBodyLimit::max(MAX_FILE_BYTES))
}
