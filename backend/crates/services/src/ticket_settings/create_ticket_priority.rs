//! Adding a priority.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
    tickets::{TicketPriority, TicketPriorityInput},
};
use uuid::Uuid;

use super::shared::{explain_name_taken, load_options};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Adds a priority.
pub async fn create_ticket_priority(
    ctx: &AppContext,
    actor: &Actor,
    input: TicketPriorityInput,
) -> ServiceResult<TicketPriority> {
    actor.require(tickets::CONFIGURE)?;
    let id = Uuid::now_v7();
    let mut tx = ctx.pool.begin().await?;
    db::ticket_settings::lock(&mut tx).await?;
    let input = input.checked()?;
    db::ticket_priorities::insert(&mut tx, id, &input)
        .await
        .map_err(explain_name_taken)?;
    let after = load_options(&mut tx).await?;
    after.check_usable()?;
    let created = after
        .priorities
        .into_iter()
        .find(|item| item.id == id)
        .ok_or(DomainError::NotFound("The priority"))?;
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
