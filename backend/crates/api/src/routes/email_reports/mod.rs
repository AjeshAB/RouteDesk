//! Reports that go out by email.

mod create_email_report;
mod delete_email_report;
mod list_email_reports;
mod preview_email_report;
mod send_report_to_me;
mod update_email_report;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            list_email_reports::list_email_reports,
            create_email_report::create_email_report
        ))
        .routes(routes!(
            update_email_report::update_email_report,
            delete_email_report::delete_email_report
        ))
        .routes(routes!(preview_email_report::preview_email_report))
        .routes(routes!(send_report_to_me::send_report_to_me))
}
