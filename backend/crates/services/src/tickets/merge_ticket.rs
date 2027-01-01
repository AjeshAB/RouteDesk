//! Merging a repeated ticket into another one.

use domain::{
    access::{Actor, catalogue::tickets},
    shared::DomainError,
    tickets::{StatusGroup, Ticket, TicketEntryInput},
};
use uuid::Uuid;

use super::shared::{load_ticket, load_ticket_to_change, record_ticket_change, type_of};
use crate::{AppContext, ServiceResult, ticket_settings::load_options};

/// Merges a ticket into another one, which is returned.
///
/// Notes and files move to the other ticket, which also gets a note with what
/// the first one said. The first one is closed without asking for a cause,
/// because that belongs to the ticket that goes on.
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
    if before.status_group != StatusGroup::Resolved {
        let options = load_options(&mut tx).await?;
        let ticket_type = type_of(&options, before.type_id)?;
        let status = options
            .statuses
            .iter()
            .filter(|status| status.input.is_active && ticket_type.input.uses(status.id))
            .find(|status| status.input.group == StatusGroup::Resolved)
            .ok_or_else(|| {
                DomainError::Conflict("This type of ticket has no status to close it.".to_owned())
            })?;
        db::tickets::set_status(&mut tx, id, status.id, &before.details).await?;
    }
    db::tickets::merge(&mut tx, id, into_id).await?;
    let mut text = format!("Merged {}: {}", before.code, before.subject);
    if let Some(description) = &before.description {
        text = format!("{text}\n\n{description}");
    }
    let note = TicketEntryInput::note(text);
    db::ticket_entries::insert(&mut tx, Uuid::now_v7(), into_id, actor.user_id, &note).await?;
    db::tickets::touch(&mut tx, into_id).await?;
    let after = load_ticket(&mut tx, actor, id).await?;
    record_ticket_change(&mut tx, actor, Some(&before), Some(&after)).await?;
    let target = load_ticket(&mut tx, actor, into_id).await?;
    tx.commit().await?;
    Ok(target)
}
