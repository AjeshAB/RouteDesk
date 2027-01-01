//! Changing a ticket type.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    fields::RecordKind,
    shared::DomainError,
    tickets::{TicketType, TicketTypeInput},
};
use uuid::Uuid;

use super::shared::{check_type_choices, explain_name_taken, load_options};
use crate::{
    AppContext, ServiceResult,
    shared::{load_fields, record_change},
};

/// Changes a ticket type or switches it off. What has it already keeps it, and
/// follows a new name.
pub async fn update_ticket_type(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: TicketTypeInput,
) -> ServiceResult<TicketType> {
    actor.require(tickets::CONFIGURE)?;
    let mut tx = ctx.pool.begin().await?;
    db::ticket_settings::lock(&mut tx).await?;
    let missing = DomainError::NotFound("The ticket type");
    let before_all = load_options(&mut tx).await?;
    let before = before_all
        .types
        .iter()
        .find(|item| item.id == id)
        .ok_or(missing.clone())?;
    let input = input.checked(&load_fields(&mut tx, RecordKind::Ticket).await?)?;
    check_type_choices(&mut tx, &before_all, &input).await?;
    db::ticket_types::update(&mut tx, id, &input)
        .await
        .map_err(explain_name_taken)?;
    let after = load_options(&mut tx).await?;
    after.check_usable()?;
    let after = after
        .types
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
