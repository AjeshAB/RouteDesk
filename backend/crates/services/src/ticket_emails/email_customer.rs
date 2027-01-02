//! Writing down emails to customers, if the administrator switched them on.

use db::ticket_emails::NewTicketEmail;
use domain::{
    ticket_emails::{TicketEmailEvent, email_subject},
    tickets::{StatusGroup, Ticket},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::ServiceResult;

/// Confirms that a new ticket of a customer has arrived.
pub(crate) async fn about_arrival(conn: &mut PgConnection, ticket: &Ticket) -> ServiceResult<()> {
    let readers = &ticket.email_addresses;
    write(conn, ticket, TicketEmailEvent::Received, readers, None).await
}

/// Passes on an answer of staff or of a rule.
pub(crate) async fn about_reply(
    conn: &mut PgConnection,
    ticket: &Ticket,
    entry_id: Uuid,
    text: &str,
) -> ServiceResult<()> {
    let answer = Some((entry_id, text));
    let readers = &ticket.email_addresses;
    write(conn, ticket, TicketEmailEvent::Replied, readers, answer).await
}

/// Tells people whom staff added to a ticket that they will hear about it.
pub(super) async fn about_being_added(
    conn: &mut PgConnection,
    ticket: &Ticket,
    added: &[String],
) -> ServiceResult<()> {
    write(conn, ticket, TicketEmailEvent::Added, added, None).await
}

/// Says that a ticket is done. Not for one that was merged, because the work goes
/// on in the other one.
pub(crate) async fn about_change(
    conn: &mut PgConnection,
    before: Option<&Ticket>,
    after: &Ticket,
) -> ServiceResult<()> {
    let was_open = before.is_some_and(|ticket| ticket.status_group != StatusGroup::Resolved);
    let is_done = after.status_group == StatusGroup::Resolved && after.merged_into_id.is_none();
    if !(was_open && is_done) {
        return Ok(());
    }
    let readers = &after.email_addresses;
    write(conn, after, TicketEmailEvent::Closed, readers, None).await
}

async fn write(
    conn: &mut PgConnection,
    ticket: &Ticket,
    event: TicketEmailEvent,
    addresses: &[String],
    answer: Option<(Uuid, &str)>,
) -> ServiceResult<()> {
    if addresses.is_empty() {
        return Ok(());
    }
    let settings = db::ticket_email_settings::load(conn).await?;
    let Some(message) = settings.input.message_for(event) else {
        return Ok(());
    };
    let statuses = db::ticket_statuses::list(conn).await?;
    let status = statuses.iter().find(|status| status.id == ticket.status_id);
    let status = status.and_then(|status| status.input.customer_name.as_deref());
    let status = status.unwrap_or(&ticket.status_name);
    let text = answer.map_or("", |(_, text)| text);
    let subject = email_subject(&ticket.code, &ticket.subject);
    let body = message.write(ticket, status, text);
    for reader in db::ticket_emails::list_readers(conn, ticket.id, addresses).await? {
        let new = NewTicketEmail {
            ticket_id: ticket.id,
            entry_id: answer.map(|(id, _)| id),
            event,
            reader: &reader,
            subject: &subject,
            body: &body,
        };
        let id = db::ticket_emails::insert(conn, new).await?;
        db::mail_logs::copy_ticket_email(conn, id).await?;
    }
    Ok(())
}
