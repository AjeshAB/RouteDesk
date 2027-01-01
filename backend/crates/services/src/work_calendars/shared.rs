//! Helpers for the services of work calendars.

use domain::{shared::DomainError, work_calendars::WorkCalendar};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{ServiceError, ServiceResult, shared::explain_constraint};

/// Loads one calendar.
pub(super) async fn load_work_calendar(
    conn: &mut PgConnection,
    id: Uuid,
) -> ServiceResult<WorkCalendar> {
    let found = db::work_calendars::list(conn).await?;
    let found = found.into_iter().find(|item| item.id == id);
    Ok(found.ok_or(DomainError::NotFound("The calendar"))?)
}

/// Explains a failed write when there is such a calendar already.
pub(super) fn explain_taken(error: sqlx::Error) -> ServiceError {
    explain_constraint(
        error,
        "work_calendars_name_unique",
        DomainError::field("name", "This name is in use already."),
    )
}
