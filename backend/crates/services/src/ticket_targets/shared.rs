//! Helpers for the services of ticket targets.

use domain::{
    shared::{DomainError, Validator},
    ticket_targets::{TicketTarget, TicketTargetInput},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    ServiceError, ServiceResult, shared::explain_constraint, ticket_settings::load_options,
};

/// Loads one target.
pub(super) async fn load_ticket_target(
    conn: &mut PgConnection,
    id: Uuid,
) -> ServiceResult<TicketTarget> {
    let found = db::ticket_targets::list(conn).await?;
    let found = found.into_iter().find(|item| item.id == id);
    Ok(found.ok_or(DomainError::NotFound("The target"))?)
}

/// Checks input, including everything that it refers to.
pub(super) async fn check_input(
    conn: &mut PgConnection,
    input: TicketTargetInput,
) -> ServiceResult<TicketTargetInput> {
    let input = input.checked()?;
    let options = load_options(conn).await?;
    let calendars = db::work_calendars::list(conn).await?;
    let has_project = match input.project_id {
        Some(id) => db::projects::find(conn, id, None).await?.is_some(),
        None => true,
    };
    let message = "Choose one of the options.";
    Validator::default()
        .check("project_id", has_project, message)
        .check(
            "type_id",
            input
                .type_id
                .is_none_or(|id| options.types.iter().any(|item| item.id == id)),
            message,
        )
        .check(
            "priority_id",
            input
                .priority_id
                .is_none_or(|id| options.priorities.iter().any(|item| item.id == id)),
            message,
        )
        .check(
            "calendar_id",
            calendars.iter().any(|item| item.id == input.calendar_id),
            message,
        )
        .finish()?;
    Ok(input)
}

/// Explains a failed write when there is such a target already.
pub(super) fn explain_taken(error: sqlx::Error) -> ServiceError {
    explain_constraint(
        error,
        "ticket_targets_scope_unique",
        DomainError::field(
            "priority_id",
            "There is a target for this project, type and priority already.",
        ),
    )
}
