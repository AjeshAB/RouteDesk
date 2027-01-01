//! Ready-made answers for customers.

mod create_saved_reply;
mod delete_saved_reply;
mod list_saved_replies;
mod list_written_replies;
mod update_saved_reply;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            list_saved_replies::list_saved_replies,
            create_saved_reply::create_saved_reply
        ))
        .routes(routes!(
            update_saved_reply::update_saved_reply,
            delete_saved_reply::delete_saved_reply
        ))
        .routes(routes!(list_written_replies::list_written_replies))
}
