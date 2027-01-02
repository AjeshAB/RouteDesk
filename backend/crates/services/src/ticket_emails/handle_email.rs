//! Deciding what an email becomes.

use chrono::Utc;
use db::received_emails::NewReceivedEmail;
use domain::{
    access::{Actor, catalogue::tickets},
    files::FileAudience,
    ticket_emails::{IncomingOutcome, answer_text, ticket_codes},
    tickets::{Ticket, TicketEntryInput, reopens_until},
};
use integrations::mail::IncomingEmail;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    keep_attachments::keep_attachments, raise_from_email::raise_from_email, sender::Sender,
};
use crate::{AppContext, ServiceResult, shared::Author, tickets::add_customer_reply};

/// The ticket that an email is about.
struct Mentioned {
    ticket: Ticket,
    /// Whether the email answers one of ours. Its id cannot be guessed, so the
    /// sender has received it.
    is_answer: bool,
}

/// Turns an email into an answer, an internal note or a new ticket, and remembers
/// what became of it.
///
/// Anyone can write any sender and any ticket code. An email therefore only gets
/// into a ticket if its sender belongs to that ticket and we can trust who sent
/// it. If not, it becomes a ticket of its own that names the ticket it is about,
/// and staff decide.
///
/// A colleague's email becomes an internal note only if it answers one of our
/// emails and our mail server confirmed the sender, because a note carries a
/// colleague's authority. A customer's email goes into the ticket if it answers
/// one of ours and was not found false, or if our mail server confirmed the
/// sender.
pub(super) async fn handle_email(
    ctx: &AppContext,
    conn: &mut PgConnection,
    mut email: IncomingEmail,
) -> ServiceResult<()> {
    if let Some(id) = &email.message_id
        && db::received_emails::is_known(conn, id).await?
    {
        return Ok(());
    }
    let is_own = ctx.mailer.sender() == Some(email.address.as_str());
    if email.is_automatic || is_own {
        return remember(conn, &email, None, IncomingOutcome::Automatic).await;
    }
    let sender = Sender::find(conn, &email).await?;
    let files = std::mem::take(&mut email.attachments);
    let mentioned = find_mentioned(conn, &email).await?;

    if let Some(Mentioned { ticket, is_answer }) = &mentioned
        && *is_answer
        && email.is_verified
        && let Some(colleague) = sender.colleague()
        && colleague.require(tickets::EDIT).is_ok()
    {
        // The customer might not be meant to read it, so a colleague answers
        // customers on screen.
        let note = TicketEntryInput::note(text_of(&email)).checked(None)?;
        let author = sender.author();
        db::ticket_entries::insert(conn, Uuid::now_v7(), ticket.id, author.of_entry(), &note)
            .await?;
        db::tickets::note_activity(conn, ticket.id).await?;
        db::tickets::touch(conn, ticket.id).await?;
        keep_attachments(ctx, conn, author, ticket.id, files, FileAudience::Staff).await?;
        return remember(conn, &email, Some(ticket.id), IncomingOutcome::Note).await;
    }

    let mut note_for_staff = None;
    if let Some(Mentioned { ticket, is_answer }) = mentioned {
        // A colleague's email that could not be trusted must not reach the
        // customer as an answer either.
        if sender.colleague().is_none()
            && (is_answer && !email.is_forged || email.is_verified)
            && may_write_in(conn, &sender, &email, &ticket).await?
        {
            if takes_answers(conn, &ticket).await? {
                let entry = TicketEntryInput::reply(text_of(&email)).checked(None)?;
                let author = sender.author();
                add_customer_reply(conn, author, &email.address, &ticket, &entry).await?;
                keep_attachments(ctx, conn, author, ticket.id, files, FileAudience::Customer)
                    .await?;
                return remember(conn, &email, Some(ticket.id), IncomingOutcome::Reply).await;
            }
            note_for_staff = Some(format!(
                "This email answers {}, which was closed some time ago.",
                ticket.code
            ));
        } else {
            note_for_staff = Some(format!(
                "This email is about {code}. It was not added there, because RouteDesk \
                 could not confirm that its sender belongs to {code}. If it does, merge \
                 this ticket into {code}.",
                code = ticket.code
            ));
        }
    }

    let may_raise = |actor: &Actor| actor.require(tickets::CREATE).is_ok();
    if !sender.actor.as_ref().is_none_or(may_raise) {
        return remember(conn, &email, None, IncomingOutcome::NotAllowed).await;
    }
    let settings = db::ticket_email_settings::load(conn).await?.input;
    if !sender.is_known && !settings.accepts_anyone {
        return remember(conn, &email, None, IncomingOutcome::UnknownSender).await;
    }
    let ticket = raise_from_email(conn, &sender, settings.type_id, &email).await?;
    if let Some(text) = note_for_staff {
        let note = TicketEntryInput::note(text);
        let author = Author::ROUTEDESK.of_entry();
        db::ticket_entries::insert(conn, Uuid::now_v7(), ticket.id, author, &note).await?;
    }
    let author = sender.author();
    keep_attachments(ctx, conn, author, ticket.id, files, FileAudience::Customer).await?;
    remember(conn, &email, Some(ticket.id), IncomingOutcome::Ticket).await
}

/// Finds the ticket of the emails that this one answers, or else the one whose code
/// is in the subject, and keeps others from changing it. A ticket that was merged
/// leads to the one that goes on.
async fn find_mentioned(
    conn: &mut PgConnection,
    email: &IncomingEmail,
) -> ServiceResult<Option<Mentioned>> {
    let ids: Vec<Uuid> = email
        .answers
        .iter()
        .filter_map(|id| id.trim_start_matches('<').split('@').next()?.parse().ok())
        .collect();
    let answered = db::ticket_emails::find_ticket(conn, &ids).await?;
    let is_answer = answered.is_some();
    let mut found = answered;
    if found.is_none() {
        found = db::tickets::find_by_code(conn, &ticket_codes(&email.subject)).await?;
    }
    if found.is_none() {
        found = db::received_emails::find_ticket(conn, &email.answers).await?;
    }
    let Some(id) = found else { return Ok(None) };
    db::tickets::lock(conn, id).await?;
    let mut ticket = db::tickets::find(conn, id).await?;
    if let Some(into_id) = ticket.as_ref().and_then(|ticket| ticket.merged_into_id) {
        db::tickets::lock(conn, into_id).await?;
        ticket = db::tickets::find(conn, into_id).await?;
    }
    Ok(ticket.map(|ticket| Mentioned { ticket, is_answer }))
}

/// Whether the sender belongs to a ticket: it is emailed to them, or they see it in
/// the customer portal and may write there.
async fn may_write_in(
    conn: &mut PgConnection,
    sender: &Sender,
    email: &IncomingEmail,
    ticket: &Ticket,
) -> ServiceResult<bool> {
    if let Some(customer) = sender.actor.as_ref().filter(|actor| actor.is_customer()) {
        if customer.require(tickets::CREATE).is_err() {
            return Ok(false);
        }
        let seen = db::customer_tickets::find(conn, customer.user_id, ticket.id).await?;
        // One without a project waits for staff to choose it.
        return Ok(seen.is_some()
            || ticket.project_id.is_none() && ticket.email_addresses.contains(&email.address));
    }
    Ok(ticket.email_addresses.contains(&email.address))
}

/// Whether an answer still goes into a ticket. One that was done long ago stays
/// closed, because its team, cause and times say nothing about a new problem.
async fn takes_answers(conn: &mut PgConnection, ticket: &Ticket) -> ServiceResult<bool> {
    let Some(resolved_at) = ticket.resolved_at else {
        return Ok(true);
    };
    let settings = db::ticket_settings::load(conn).await?;
    Ok(reopens_until(resolved_at, settings.input.reopen_days) >= Utc::now())
}

/// What the sender wrote, without what they quote.
fn text_of(email: &IncomingEmail) -> String {
    let text = answer_text(&email.text);
    if text.is_empty() {
        "This email has no text.".to_owned()
    } else {
        text
    }
}

async fn remember(
    conn: &mut PgConnection,
    email: &IncomingEmail,
    ticket_id: Option<Uuid>,
    outcome: IncomingOutcome,
) -> ServiceResult<()> {
    let new = NewReceivedEmail {
        message_id: email.message_id.as_deref(),
        address: Some(&email.address),
        subject: Some(&email.subject),
        ticket_id,
    };
    let id = db::received_emails::insert(conn, new, outcome).await?;
    Ok(db::mail_logs::copy_received_email(conn, id).await?)
}
