//! Removing a rule.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
};
use uuid::Uuid;

use super::shared::load_ticket_rule;
use crate::{AppContext, ServiceResult, shared::record_change};

/// Removes a rule.
pub async fn delete_ticket_rule(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require(tickets::CONFIGURE)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_ticket_rule(&mut tx, id).await?;
    db::ticket_rules::delete(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::TicketSetting, id),
        ChangeAction::Deleted,
        Changes::between(Some(&before), None),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
