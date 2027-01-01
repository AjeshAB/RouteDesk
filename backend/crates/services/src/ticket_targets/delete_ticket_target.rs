//! Removing a target.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
};
use uuid::Uuid;

use super::shared::load_ticket_target;
use crate::{AppContext, ServiceResult, shared::record_change, tickets::refresh_all_clocks};

/// Removes a target.
pub async fn delete_ticket_target(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require(tickets::CONFIGURE)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_ticket_target(&mut tx, id).await?;
    db::ticket_targets::delete(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::TicketSetting, id),
        ChangeAction::Deleted,
        Changes::between(Some(&before), None),
    )
    .await?;
    refresh_all_clocks(&mut tx).await?;
    tx.commit().await?;
    Ok(())
}
