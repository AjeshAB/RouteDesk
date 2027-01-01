//! Turning a message from the contact form into a ticket.

use chrono::{Duration, Utc};
use db::tickets::NewTicket;
use domain::{
    contact_requests::{ContactRequestInput, MAX_PER_ADDRESS_PER_HOUR, MAX_PER_HOUR},
    shared::DomainError,
    ticket_rules::RuleTrigger,
    tickets::{TicketEntryInput, TicketInput},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    AppContext, ServiceResult,
    shared::Author,
    ticket_emails::email_customer,
    ticket_settings::load_options,
    tickets::{active_team, settle_ticket, type_of},
};

/// Raises a ticket for a message from the public website.
///
/// Anyone may send the form, without a login, so there is no `Actor`. The
/// ticket gets the type that emails from strangers get (Settings > Emails), and
/// with it that type's team, which is Sales at the start. Staff answer it like
/// any ticket raised by email.
///
/// A message that a program filled in is dropped without an error, so that the
/// program cannot tell.
pub async fn send_contact_request(
    ctx: &AppContext,
    input: ContactRequestInput,
) -> ServiceResult<()> {
    if input.is_from_a_program() {
        return Ok(());
    }
    let input = input.checked()?;
    let mut tx = ctx.pool.begin().await?;
    db::contact_requests::lock(&mut tx).await?;
    check_limits(&mut tx, &input.email).await?;

    let ticket_id = raise_ticket(&mut tx, &input).await?;
    db::contact_requests::insert(&mut tx, &input.email, ticket_id).await?;
    tx.commit().await?;
    Ok(())
}

/// Refuses a message once one address, or everyone together, wrote too often.
async fn check_limits(conn: &mut PgConnection, email: &str) -> ServiceResult<()> {
    let hour_ago = Utc::now() - Duration::hours(1);
    let by_address = db::contact_requests::count_since(conn, Some(email), hour_ago).await?;
    if by_address >= MAX_PER_ADDRESS_PER_HOUR {
        return Err(DomainError::Conflict(
            "You have sent several messages in the last hour. We will answer them, so \
             please wait before you write again."
                .to_owned(),
        )
        .into());
    }
    let by_everyone = db::contact_requests::count_since(conn, None, hour_ago).await?;
    if by_everyone >= MAX_PER_HOUR {
        return Err(DomainError::Conflict(
            "The form cannot take more messages right now. Please try again in an hour, \
             or write to us by email."
                .to_owned(),
        )
        .into());
    }
    Ok(())
}

/// Raises the ticket and returns its id.
async fn raise_ticket(conn: &mut PgConnection, input: &ContactRequestInput) -> ServiceResult<Uuid> {
    let type_id = db::ticket_email_settings::load(conn).await?.input.type_id;
    let options = load_options(conn).await?;
    let ticket_type = type_of(&options, type_id)?;
    let ticket = TicketInput {
        subject: input.subject(),
        description: Some(input.description()),
        type_id,
        priority_id: ticket_type.input.default_priority_id,
        team_id: active_team(conn, ticket_type.input.default_team_id).await?,
        project_id: None,
        location_id: None,
        link_id: None,
        is_for_customer: false,
        details: Default::default(),
    };
    let id = Uuid::now_v7();
    let sender = input.sender_label();
    let new = NewTicket {
        id,
        status_id: options.starting_status(ticket_type),
        created_by: None,
        follows_link: false,
        awaits_reply: true,
        email_addresses: vec![input.email.clone()],
        sender: Some(sender.clone()),
    };
    db::tickets::insert(conn, new, &ticket).await?;
    let note = TicketEntryInput::note(
        "Sent with the contact form of the website. Nobody has checked who wrote it.".to_owned(),
    );
    let routedesk = Author::ROUTEDESK.of_entry();
    db::ticket_entries::insert(conn, Uuid::now_v7(), id, routedesk, &note).await?;

    let author = Author::by_email(None, &sender);
    let ticket = settle_ticket(conn, author, RuleTrigger::Created, None, id).await?;
    // Tells the visitor that the message arrived, if that email is switched on.
    email_customer::about_arrival(conn, &ticket).await?;
    Ok(id)
}
