//! Adding a target.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    ticket_targets::{TicketTarget, TicketTargetInput},
};
use uuid::Uuid;

use super::shared::{check_input, explain_taken, load_ticket_target};
use crate::{AppContext, ServiceResult, shared::record_change, tickets::refresh_all_clocks};

/// Adds a target.
pub async fn create_ticket_target(
    ctx: &AppContext,
    actor: &Actor,
    input: TicketTargetInput,
) -> ServiceResult<TicketTarget> {
    actor.require(tickets::CONFIGURE)?;
    let id = Uuid::now_v7();
    let mut tx = ctx.pool.begin().await?;
    let input = check_input(&mut tx, input).await?;
    db::ticket_targets::insert(&mut tx, id, &input)
        .await
        .map_err(explain_taken)?;
    let created = load_ticket_target(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::TicketSetting, id),
        ChangeAction::Created,
        Changes::between(None, Some(&created)),
    )
    .await?;
    refresh_all_clocks(&mut tx).await?;
    tx.commit().await?;
    Ok(created)
}
