//! Helpers for the services of tickets.

use domain::{
    access::Actor,
    change_log::{ChangeAction, EntityType},
    fields::{RecordFields, RecordKind},
    shared::{DomainError, Validator},
    tickets::{Ticket, TicketInput, TicketOptions, TicketType, ticket_changes},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    ServiceResult,
    links::load_link,
    locations::load_location,
    projects::load_project,
    shared::{Author, load_fields, record_change},
};

/// Loads a ticket for staff. Customers are turned away: they have services of
/// their own in `customer_tickets`, which leave out what is not for them.
pub(crate) async fn load_ticket(
    conn: &mut PgConnection,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<Ticket> {
    actor.require_staff()?;
    let found = db::tickets::find(conn, id).await?;
    Ok(found.ok_or(DomainError::NotFound("The ticket"))?)
}

/// Like [`load_ticket`], and keeps others from changing it at the same time.
pub(super) async fn load_ticket_to_change(
    conn: &mut PgConnection,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<Ticket> {
    db::tickets::lock(conn, id).await?;
    load_ticket(conn, actor, id).await
}

/// Loads the details that tickets of a type ask for.
pub(super) async fn load_type_fields(
    conn: &mut PgConnection,
    ticket_type: &TicketType,
) -> ServiceResult<RecordFields> {
    let fields = load_fields(conn, RecordKind::Ticket).await?;
    Ok(fields.hiding(&ticket_type.input.hidden_fields))
}

/// Finds the type of a ticket.
pub(crate) fn type_of(options: &TicketOptions, id: Uuid) -> Result<&TicketType, DomainError> {
    options
        .types
        .iter()
        .find(|item| item.id == id)
        .ok_or_else(|| DomainError::field("type_id", "Choose one of the options."))
}

/// Cleans and checks input, and fills in what follows from its link or location.
/// A choice that is switched off is fine only if the ticket `before` had it.
pub(super) async fn check_input(
    conn: &mut PgConnection,
    actor: &Actor,
    options: &TicketOptions,
    input: TicketInput,
    before: Option<&Ticket>,
) -> ServiceResult<TicketInput> {
    let ticket_type = type_of(options, input.type_id)?;
    let fields = load_type_fields(conn, ticket_type).await?;
    let input = input.checked(&fields)?;
    let team_is_in_use = match input.team_id {
        Some(id) => db::teams::find(conn, id)
            .await?
            .is_some_and(|team| team.is_active),
        None => true,
    };
    let priority_is_in_use = options
        .priorities
        .iter()
        .any(|priority| priority.id == input.priority_id && priority.input.is_active);
    let message = "Choose one of the options.";
    Validator::default()
        .check(
            "type_id",
            ticket_type.input.is_active
                || before.is_some_and(|ticket| ticket.type_id == input.type_id),
            message,
        )
        .check(
            "priority_id",
            priority_is_in_use
                || before.is_some_and(|ticket| ticket.priority_id == input.priority_id),
            message,
        )
        .check(
            "team_id",
            team_is_in_use || before.is_some_and(|ticket| ticket.team_id == input.team_id),
            message,
        )
        .finish()?;
    resolve_place(conn, actor, input).await
}

/// Takes the location from the link and the project from the location, so that
/// the three can never disagree.
pub(crate) async fn resolve_place(
    conn: &mut PgConnection,
    actor: &Actor,
    mut input: TicketInput,
) -> ServiceResult<TicketInput> {
    if let Some(id) = input.link_id {
        let link = load_link(conn, actor, id).await?;
        input.location_id = Some(link.location_id);
        input.project_id = Some(link.project_id);
    } else if let Some(id) = input.location_id {
        input.project_id = Some(load_location(conn, actor, id).await?.project_id);
    } else if let Some(id) = input.project_id {
        load_project(conn, actor, id).await?;
    }
    // Without a project, there is no customer who could see it.
    input.is_for_customer &= input.project_id.is_some();
    Ok(input)
}

/// Records what differs between two versions of a ticket. Pass `None` for one
/// that is new or gone.
pub(crate) async fn record_ticket_change(
    conn: &mut PgConnection,
    author: Author<'_>,
    before: Option<&Ticket>,
    after: Option<&Ticket>,
) -> ServiceResult<()> {
    let action = match (before, after) {
        (None, _) => ChangeAction::Created,
        (_, None) => ChangeAction::Deleted,
        _ => ChangeAction::Updated,
    };
    let Some(ticket) = after.or(before) else {
        return Ok(());
    };
    let changes = ticket_changes(before, after);
    record_change(
        conn,
        author,
        (EntityType::Ticket, ticket.id),
        action,
        changes,
    )
    .await
}
