//! Writing in the timeline of a ticket.

use domain::{
    access::{Actor, catalogue::tickets},
    shared::DomainError,
    tickets::{TicketEntry, TicketEntryInput},
};
use uuid::Uuid;

use super::{
    entry_rules::{check_entry, require_mentionable},
    shared::load_ticket_to_change,
    tell_staff,
    ticket_clock::refresh_clock,
};
use crate::{AppContext, ServiceResult, shared::Author, ticket_emails::email_customer};

/// Adds a note, call, visit or reply to the customer, and tells the colleagues whom
/// a note mentions. The entry is its own record in the timeline, so it is not
/// repeated in the change log.
pub async fn add_ticket_entry(
    ctx: &AppContext,
    actor: &Actor,
    ticket_id: Uuid,
    input: TicketEntryInput,
) -> ServiceResult<TicketEntry> {
    actor.require(tickets::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let ticket = load_ticket_to_change(&mut tx, actor, ticket_id).await?;
    if input.is_public && !ticket.can_be_answered() {
        return Err(DomainError::Conflict(
            "A reply would reach nobody. Edit the ticket and tick \"The customer sees this \
             ticket\", or add somebody to email."
                .to_owned(),
        )
        .into());
    }
    let input = check_entry(&mut tx, input, None).await?;
    let id = Uuid::now_v7();
    require_mentionable(&mut tx, &input).await?;
    let author = Author::from(actor);
    db::ticket_entries::insert(&mut tx, id, ticket_id, author.of_entry(), &input).await?;
    db::tickets::note_activity(&mut tx, ticket_id).await?;
    if input.is_public {
        db::tickets::set_awaits_reply(&mut tx, ticket_id, false).await?;
        db::ticket_clocks::note_first_reply(&mut tx, ticket_id).await?;
        refresh_clock(&mut tx, ticket_id).await?;
        email_customer::about_reply(&mut tx, &ticket, id, &input.body).await?;
    } else {
        let told = input.mentioned_ids.clone();
        tell_staff::in_words(&mut tx, author, ticket_id, told, &input.body).await?;
        db::tickets::touch(&mut tx, ticket_id).await?;
    }
    let (created, _) = db::ticket_entries::find(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The entry"))?;
    tx.commit().await?;
    Ok(created)
}
