//! Writing in the timeline of a ticket.

use domain::{
    access::{Actor, catalogue::tickets},
    shared::DomainError,
    tickets::{TicketEntry, TicketEntryInput},
};
use uuid::Uuid;

use super::{entry_rules::check_entry, shared::load_ticket_to_change};
use crate::{AppContext, ServiceResult};

/// Adds a note, call, visit or reply to the customer. The entry is its own record in the timeline, so
/// it is not repeated in the change log.
pub async fn add_ticket_entry(
    ctx: &AppContext,
    actor: &Actor,
    ticket_id: Uuid,
    input: TicketEntryInput,
) -> ServiceResult<TicketEntry> {
    actor.require(tickets::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let ticket = load_ticket_to_change(&mut tx, actor, ticket_id).await?;
    if input.is_public && !ticket.is_for_customer {
        return Err(DomainError::Conflict(
            "The customer does not see this ticket. Edit it and tick \"The customer sees this \
             ticket\" first."
                .to_owned(),
        )
        .into());
    }
    let input = check_entry(&mut tx, input, None).await?;
    let id = Uuid::now_v7();
    db::ticket_entries::insert(&mut tx, id, ticket_id, actor.user_id, false, &input).await?;
    if input.is_public {
        db::tickets::set_awaits_reply(&mut tx, ticket_id, false).await?;
    } else {
        db::tickets::touch(&mut tx, ticket_id).await?;
    }
    let (created, _) = db::ticket_entries::find(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The entry"))?;
    tx.commit().await?;
    Ok(created)
}
