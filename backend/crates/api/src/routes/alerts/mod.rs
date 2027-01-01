//! Alerts, their rules and pauses.

mod end_alert_pause;
mod list_alert_pauses;
mod list_alert_rules;
mod list_alerts;
mod list_recipient_options;
mod owner_query;
mod read_alerts;
mod reset_alert_rule;
mod set_alert_rule;
mod start_alert_pause;
mod take_alert;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_alerts::list_alerts))
        .routes(routes!(read_alerts::read_alerts))
        .routes(routes!(take_alert::take_alert))
        .routes(routes!(list_alert_rules::list_alert_rules))
        .routes(routes!(
            set_alert_rule::set_alert_rule,
            reset_alert_rule::reset_alert_rule
        ))
        .routes(routes!(list_recipient_options::list_recipient_options))
        .routes(routes!(
            list_alert_pauses::list_alert_pauses,
            start_alert_pause::start_alert_pause
        ))
        .routes(routes!(end_alert_pause::end_alert_pause))
}
