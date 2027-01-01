//! Projects: one for each customer.

mod create_project;
mod delete_project;
mod get_project;
mod list_projects;
mod update_project;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            list_projects::list_projects,
            create_project::create_project
        ))
        .routes(routes!(
            get_project::get_project,
            update_project::update_project,
            delete_project::delete_project
        ))
}
