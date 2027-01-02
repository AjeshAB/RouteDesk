//! The mail log: every email that was sent or read.

mod get_mail_log;
mod get_mail_log_summary;
mod list_mail_logs;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_mail_logs::list_mail_logs))
        .routes(routes!(get_mail_log_summary::get_mail_log_summary))
        .routes(routes!(get_mail_log::get_mail_log))
}
