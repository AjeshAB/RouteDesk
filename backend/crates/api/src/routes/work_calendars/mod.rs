//! Working hours and holidays.

mod create_work_calendar;
mod delete_work_calendar;
mod list_work_calendars;
mod update_work_calendar;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            list_work_calendars::list_work_calendars,
            create_work_calendar::create_work_calendar
        ))
        .routes(routes!(
            update_work_calendar::update_work_calendar,
            delete_work_calendar::delete_work_calendar
        ))
}
