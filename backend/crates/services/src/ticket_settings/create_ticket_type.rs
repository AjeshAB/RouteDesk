//! Adding a ticket type.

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

/// Adds a ticket type.
pub async fn create_ticket_type(
    ctx: &AppContext,
    actor: &Actor,
    input: TicketTypeInput,
) -> ServiceResult<TicketType> {
    actor.require(tickets::CONFIGURE)?;
    let id = Uuid::now_v7();
    let mut tx = ctx.pool.begin().await?;
    db::ticket_settings::lock(&mut tx).await?;
    let input = input.checked(&load_fields(&mut tx, RecordKind::Ticket).await?)?;
    let before_all = load_options(&mut tx).await?;
    check_type_choices(&mut tx, &before_all, &input).await?;
    db::ticket_types::insert(&mut tx, id, &input)
        .await
        .map_err(explain_name_taken)?;
    let after = load_options(&mut tx).await?;
    after.check_usable()?;
    let created = after
        .types
        .into_iter()
        .find(|item| item.id == id)
        .ok_or(DomainError::NotFound("The ticket type"))?;
    record_change(
        &mut tx,
        actor,
        (EntityType::TicketSetting, id),
        ChangeAction::Created,
        Changes::between(None, Some(&created)),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
