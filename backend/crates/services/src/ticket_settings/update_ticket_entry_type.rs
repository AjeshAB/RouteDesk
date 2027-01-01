//! Changing a kind of entry.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
    tickets::{TicketEntryType, TicketEntryTypeInput},
};
use uuid::Uuid;

use super::shared::{explain_name_taken, load_options};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Changes a kind of entry or switches it off. What has it already keeps it, and
/// follows a new name.
pub async fn update_ticket_entry_type(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: TicketEntryTypeInput,
) -> ServiceResult<TicketEntryType> {
    actor.require(tickets::CONFIGURE)?;
    let mut tx = ctx.pool.begin().await?;
    db::ticket_settings::lock(&mut tx).await?;
    let missing = DomainError::NotFound("The kind of entry");
    let before_all = load_options(&mut tx).await?;
    let before = before_all
        .entry_types
        .iter()
        .find(|item| item.id == id)
        .ok_or(missing.clone())?;
    let input = input.checked()?;
    db::ticket_entry_types::update(&mut tx, id, &input)
        .await
        .map_err(explain_name_taken)?;
    let after = load_options(&mut tx).await?;
    after.check_usable()?;
    let after = after
        .entry_types
        .into_iter()
        .find(|item| item.id == id)
        .ok_or(missing)?;
    record_change(
        &mut tx,
        actor,
        (EntityType::TicketSetting, id),
        ChangeAction::Updated,
        Changes::between(Some(before), Some(&after)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
