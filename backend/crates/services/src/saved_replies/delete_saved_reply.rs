//! Removing a saved reply.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::load_saved_reply;
use crate::{AppContext, ServiceResult, shared::record_change};

/// Removes a saved reply. Refused while a rule sends it.
pub async fn delete_saved_reply(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require(tickets::CONFIGURE)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_saved_reply(&mut tx, id).await?;
    let rules = db::ticket_rules::names_by_saved_reply(&mut tx, id).await?;
    if !rules.is_empty() {
        return Err(DomainError::Conflict(format!(
            "These rules send this reply: {}. Change them first.",
            rules.join(", ")
        ))
        .into());
    }
    db::saved_replies::delete(&mut tx, id).await?;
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
