//! Turning an email into a new ticket.

use db::tickets::NewTicket;
use domain::{
    ticket_emails::whole_text,
    ticket_rules::RuleTrigger,
    tickets::{Ticket, TicketEntryInput, TicketInput},
};
use integrations::mail::IncomingEmail;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{email_customer, sender::Sender};
use crate::{
    ServiceResult,
    shared::Author,
    ticket_settings::load_options,
    tickets::{active_team, settle_ticket, type_of},
};

/// Longest subject of a ticket.
const MAX_SUBJECT: usize = 200;
/// Confirmations that one address gets in an hour. Another program that answers
/// each of ours would otherwise never stop.
const MAX_CONFIRMATIONS_PER_HOUR: i64 = 5;

/// Raises a ticket. It belongs to a project if the sender has exactly one. If not,
/// staff choose it. `type_id` is the type that the settings name.
///
/// Details that this type insists on are not asked for: an email has none, and it
/// must not get lost over that.
pub(super) async fn raise_from_email(
    conn: &mut PgConnection,
    sender: &Sender,
    type_id: Uuid,
    email: &IncomingEmail,
) -> ServiceResult<Ticket> {
    let options = load_options(conn).await?;
    let ticket_type = type_of(&options, type_id)?;
    let project_id = match sender.project_ids.as_slice() {
        [only] => Some(*only),
        _ => None,
    };
    let is_colleague = sender.colleague().is_some();
    let subject: String = email.subject.chars().take(MAX_SUBJECT).collect();
    let text = whole_text(&email.text);
    let input = TicketInput {
        subject: if subject.is_empty() {
            "Email without a subject".to_owned()
        } else {
            subject
        },
        description: (!text.is_empty()).then_some(text),
        type_id,
        priority_id: ticket_type.input.default_priority_id,
        team_id: active_team(conn, ticket_type.input.default_team_id).await?,
        project_id,
        location_id: None,
        link_id: None,
        is_for_customer: project_id.is_some() && ticket_type.input.is_for_customers,
        details: Default::default(),
    };
    let id = Uuid::now_v7();
    let new = NewTicket {
        id,
        status_id: options.starting_status(ticket_type),
        created_by: sender.actor.as_ref().map(|actor| actor.user_id),
        follows_link: false,
        awaits_reply: !is_colleague,
        email_addresses: vec![email.address.clone()],
        sender: Some(sender.label.clone()),
    };
    db::tickets::insert(conn, new, &input).await?;
    for note in notes_for_staff(sender, email) {
        let note = TicketEntryInput::note(note);
        let author = Author::ROUTEDESK.of_entry();
        db::ticket_entries::insert(conn, Uuid::now_v7(), id, author, &note).await?;
    }
    let ticket = settle_ticket(conn, sender.author(), RuleTrigger::Created, None, id).await?;
    let recent = db::received_emails::count_recent_tickets(conn, &email.address).await?;
    if !is_colleague && recent < MAX_CONFIRMATIONS_PER_HOUR {
        email_customer::about_arrival(conn, &ticket).await?;
    }
    Ok(ticket)
}

/// What staff should know before they answer.
fn notes_for_staff(sender: &Sender, email: &IncomingEmail) -> Vec<String> {
    let mut notes = Vec::new();
    if email.is_forged {
        notes.push(format!(
            "Be careful: the mail server could not confirm that this email is from {}.",
            email.address
        ));
    }
    if sender.project_ids.len() > 1 {
        notes.push(
            "The sender belongs to several projects. Edit the ticket to choose the right one, \
             so that the customer sees it."
                .to_owned(),
        );
    }
    notes
}
