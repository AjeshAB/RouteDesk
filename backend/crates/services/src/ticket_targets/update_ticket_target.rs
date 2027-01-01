//! Changing a target.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    ticket_targets::{TicketTarget, TicketTargetInput},
};
use uuid::Uuid;

use super::shared::{check_input, explain_taken, load_ticket_target};
use crate::{AppContext, ServiceResult, shared::record_change, tickets::refresh_all_clocks};

/// Changes a target. Open tickets go by it at once.
pub async fn update_ticket_target(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: TicketTargetInput,
) -> ServiceResult<TicketTarget> {
    actor.require(tickets::CONFIGURE)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_ticket_target(&mut tx, id).await?;
    let input = check_input(&mut tx, input).await?;
    db::ticket_targets::update(&mut tx, id, &input)
        .await
        .map_err(explain_taken)?;
    let after = load_ticket_target(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::TicketSetting, id),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&after)),
    )
    .await?;
    refresh_all_clocks(&mut tx).await?;
    tx.commit().await?;
    Ok(after)
}
