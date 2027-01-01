//! Files of projects, locations, ISPs and links.

mod create_file;
mod delete_file;
mod get_file_content;
mod list_files;
mod update_file;

use axum::extract::DefaultBodyLimit;
use domain::files::MAX_FILE_BYTES;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    let uploads = OpenApiRouter::new()
        .routes(routes!(create_file::create_file))
        .layer(DefaultBodyLimit::max(MAX_FILE_BYTES));
    OpenApiRouter::new()
        .merge(uploads)
        .routes(routes!(list_files::list_files))
        .routes(routes!(update_file::update_file, delete_file::delete_file))
        .routes(routes!(get_file_content::get_file_content))
}
