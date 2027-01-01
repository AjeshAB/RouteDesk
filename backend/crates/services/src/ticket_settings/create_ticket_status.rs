//! Adding a status.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    fields::RecordKind,
    shared::DomainError,
    tickets::{TicketStatus, TicketStatusInput},
};
use uuid::Uuid;

use super::shared::{explain_name_taken, load_options};
use crate::{
    AppContext, ServiceResult,
    shared::{load_fields, record_change},
};

/// Adds a status.
pub async fn create_ticket_status(
    ctx: &AppContext,
    actor: &Actor,
    input: TicketStatusInput,
) -> ServiceResult<TicketStatus> {
    actor.require(tickets::CONFIGURE)?;
    let id = Uuid::now_v7();
    let mut tx = ctx.pool.begin().await?;
    db::ticket_settings::lock(&mut tx).await?;
    let input = input.checked(&load_fields(&mut tx, RecordKind::Ticket).await?)?;
    db::ticket_statuses::insert(&mut tx, id, &input)
        .await
        .map_err(explain_name_taken)?;
    let after = load_options(&mut tx).await?;
    after.check_usable()?;
    let created = after
        .statuses
        .into_iter()
        .find(|item| item.id == id)
        .ok_or(DomainError::NotFound("The status"))?;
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
