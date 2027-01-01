//! Correcting what one wrote in a timeline.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
    tickets::{TicketEntry, TicketEntryInput},
};
use uuid::Uuid;

use super::{entry_rules::check_entry, shared::load_ticket_to_change};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Stores a corrected entry, which stays a note or a reply. Only its author can do this, and the timeline keeps
/// the old text.
pub async fn correct_ticket_entry(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: TicketEntryInput,
) -> ServiceResult<TicketEntry> {
    actor.require(tickets::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let missing = DomainError::NotFound("The entry");
    let (_, ticket_id) = db::ticket_entries::find(&mut tx, id)
        .await?
        .ok_or(missing.clone())?;
    load_ticket_to_change(&mut tx, actor, ticket_id).await?;
    // Read again, now that nobody else can change it.
    let (before, _) = db::ticket_entries::find(&mut tx, id)
        .await?
        .ok_or(missing.clone())?;
    if before.author_id != Some(actor.user_id) {
        return Err(DomainError::Forbidden(
            "Only the person who wrote this can correct it.".to_owned(),
        )
        .into());
    }
    let input = check_entry(&mut tx, input, before.type_id).await?;
    db::ticket_entries::update(&mut tx, id, &input).await?;
    db::tickets::touch(&mut tx, ticket_id).await?;
    let (after, _) = db::ticket_entries::find(&mut tx, id)
        .await?
        .ok_or(missing)?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Ticket, ticket_id),
        ChangeAction::Updated,
        Changes::default()
            .compare("kind", &before.type_name, &after.type_name)
            .compare("text", &before.body, &after.body)
            .compare("minutes", &before.duration_minutes, &after.duration_minutes)
            .labelled("Corrected entry"),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
