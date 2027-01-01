//! Helpers for the services of ticket settings.

use domain::{
    shared::{DomainError, Validator},
    tickets::{TicketOptions, TicketTypeInput},
};
use sqlx::PgConnection;

use crate::{ServiceError, ServiceResult, shared::explain_constraints};

/// Loads every list that shapes tickets.
pub(crate) async fn load_options(conn: &mut PgConnection) -> ServiceResult<TicketOptions> {
    Ok(TicketOptions {
        settings: db::ticket_settings::load(conn).await?,
        statuses: db::ticket_statuses::list(conn).await?,
        types: db::ticket_types::list(conn).await?,
        priorities: db::ticket_priorities::list(conn).await?,
        entry_types: db::ticket_entry_types::list(conn).await?,
    })
}

/// Checks that the statuses, priority and team that a type refers to exist.
pub(super) async fn check_type_choices(
    conn: &mut PgConnection,
    options: &TicketOptions,
    input: &TicketTypeInput,
) -> ServiceResult<()> {
    let team_is_in_use = match input.default_team_id {
        Some(id) => db::teams::find(conn, id)
            .await?
            .is_some_and(|team| team.is_active),
        None => true,
    };
    let message = "Choose one of the options.";
    Validator::default()
        .check("default_team_id", team_is_in_use, message)
        .check(
            "default_priority_id",
            options
                .priorities
                .iter()
                .any(|priority| priority.id == input.default_priority_id),
            message,
        )
        .check(
            "status_ids",
            input
                .status_ids
                .iter()
                .all(|id| options.statuses.iter().any(|status| status.id == *id)),
            message,
        )
        .finish()?;
    Ok(())
}

/// Explains a failed write when the list already has this name.
pub(super) fn explain_name_taken(error: sqlx::Error) -> ServiceError {
    let taken = DomainError::field("name", "This name is in use already.");
    explain_constraints(
        error,
        [
            ("ticket_statuses_name_unique", taken.clone()),
            ("ticket_types_name_unique", taken.clone()),
            ("ticket_priorities_name_unique", taken.clone()),
            ("ticket_entry_types_name_unique", taken),
        ],
    )
}
