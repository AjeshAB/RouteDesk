//! Helpers for the services of customer tickets.

use domain::{
    access::Actor,
    fields::{RecordFields, RecordKind, catalogue::ticket::OUTCOME},
    shared::DomainError,
    tickets::{CustomerTicket, TicketTypeInput},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    ServiceResult,
    shared::{hide_from_customer, load_fields},
};

/// Stops with an error if the person is not a customer. Staff have services of
/// their own, which show everything.
pub(super) fn require_customer(actor: &Actor) -> Result<Uuid, DomainError> {
    actor.limited_to().ok_or_else(|| {
        DomainError::Forbidden("This page is for customers. Use the tickets of staff.".to_owned())
    })
}

/// Loads a ticket, if it is for this customer. Others are told that it does not
/// exist.
pub(crate) async fn load_customer_ticket(
    conn: &mut PgConnection,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<CustomerTicket> {
    let user_id = require_customer(actor)?;
    let mut ticket = db::customer_tickets::find(conn, user_id, id)
        .await?
        .ok_or(DomainError::NotFound("The ticket"))?;
    hide_from_customer(conn, actor, RecordKind::Ticket, [&mut ticket.details]).await?;
    Ok(ticket)
}

/// Keys of the details that a customer is not asked for when raising a ticket.
pub(super) fn keys_not_asked(fields: &RecordFields, ticket_type: &TicketTypeInput) -> Vec<String> {
    let outcome = fields.groups.iter().filter(|group| group.key == OUTCOME);
    let mut keys = ticket_type.hidden_fields.clone();
    keys.extend(outcome.flat_map(|group| group.fields.iter().map(|field| field.key.clone())));
    keys
}

/// Loads the details that a customer is asked for.
pub(super) async fn load_asked_fields(
    conn: &mut PgConnection,
    ticket_type: &TicketTypeInput,
) -> ServiceResult<RecordFields> {
    let fields = load_fields(conn, RecordKind::Ticket).await?;
    let keys = keys_not_asked(&fields, ticket_type);
    Ok(fields.hiding(&keys).for_customers())
}
