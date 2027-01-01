//! RouteDesk's HTTP API.
//!
//! This crate translates between HTTP and the use cases in `services`. Handlers
//! read the request, call one service and shape the answer. They contain no
//! business rules and no permission checks of their own.

mod alert_timer;
mod billing_timer;
mod cookies;
mod email_report_timer;
mod error;
mod extractors;
mod file_headers;
mod file_timer;
mod mail_timer;
mod middleware;
mod openapi;
mod router;
mod routes;
mod state;
mod ticket_timer;

pub use alert_timer::run_alert_timer;
pub use billing_timer::run_billing_timer;
pub use email_report_timer::run_email_report_timer;
pub use file_timer::run_file_timer;
pub use mail_timer::run_mail_timer;
pub use openapi::openapi_document;
pub use router::build_router;
pub use state::{AppState, HttpSettings};
pub use ticket_timer::run_ticket_timer;
