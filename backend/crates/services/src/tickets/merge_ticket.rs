//! Merging a repeated ticket into another one.

use domain::{
    access::{Actor, catalogue::tickets},
    shared::DomainError,
    ticket_emails::checked_addresses,
    ticket_rules::RuleTrigger,
    tickets::{StatusGroup, Ticket, TicketEntryInput},
};
use uuid::Uuid;

use super::{
    settle_ticket::settle_ticket,
    shared::{load_ticket, load_ticket_to_change, type_of},
};
use crate::{AppContext, ServiceResult, shared::Author, ticket_settings::load_options};

/// Merges a ticket into another one, which is returned.
///
/// Notes and files move to the other ticket, which also gets a note with what
/// the first one said. The first one is closed without asking for a cause,
/// because that belongs to the ticket that goes on.
///
/// A customer who sees the first ticket must be able to follow it to the other
/// one, and must not get to see there what was kept from them here.
pub async fn merge_ticket(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    into_id: Uuid,
) -> ServiceResult<Ticket> {
    actor.require(tickets::EDIT)?;
    if id == into_id {
        return Err(DomainError::field("into_id", "Choose another ticket.").into());
    }
    let mut tx = ctx.pool.begin().await?;
    // Always in the same order, so that two merges cannot wait for each other.
    for id in [id.min(into_id), id.max(into_id)] {
        db::tickets::lock(&mut tx, id).await?;
    }
    let before = load_ticket_to_change(&mut tx, actor, id).await?;
    let target = load_ticket(&mut tx, actor, into_id).await?;
    for ticket in [&before, &target] {
        if let Some(code) = &ticket.merged_into_code {
            return Err(DomainError::Conflict(format!(
                "{} was merged into {code}. Choose {code} instead.",
                ticket.code
            ))
            .into());
        }
    }
    let same_customer = before.project_id == target.project_id;
    if before.is_for_customer && !(target.is_for_customer && same_customer) {
        return Err(DomainError::Conflict(format!(
            "The customer sees {} but would not see {}. Merge only into a ticket that the same \
             customer sees.",
            before.code, target.code
        ))
        .into());
    }
    if !before.is_for_customer {
        db::tickets::hide_from_customers(&mut tx, id).await?;
    }
    if before.status_group != StatusGroup::Resolved {
        let options = load_options(&mut tx).await?;
        let ticket_type = type_of(&options, before.type_id)?;
        let status_id = options.closing_status(ticket_type)?;
        db::tickets::set_status(&mut tx, id, status_id, &before.details).await?;
    }
    db::tickets::merge(&mut tx, id, into_id).await?;
    if same_customer {
        // Whoever was emailed about the first one hears how the other one goes on.
        let all: Vec<_> = [&target, &before]
            .into_iter()
            .flat_map(|ticket| ticket.email_addresses.iter().cloned())
            .collect();
        if let Ok(all) = checked_addresses(&all) {
            db::tickets::set_email_addresses(&mut tx, into_id, &all).await?;
        }
    }
    let mut text = format!("Merged {}: {}", before.code, before.subject);
    if let Some(description) = &before.description {
        text = format!("{text}\n\n{description}");
    }
    let note = TicketEntryInput::note(text);
    db::ticket_entries::insert(
        &mut tx,
        Uuid::now_v7(),
        into_id,
        Author::from(actor).of_entry(),
        &note,
    )
    .await?;
    if before.awaits_reply && target.status_group != StatusGroup::Resolved {
        db::tickets::set_awaits_reply(&mut tx, into_id, true).await?;
    } else {
        db::tickets::touch(&mut tx, into_id).await?;
    }
    settle_ticket(&mut tx, actor, RuleTrigger::Changed, Some(&before), id).await?;
    let target = load_ticket(&mut tx, actor, into_id).await?;
    tx.commit().await?;
    Ok(target)
}
