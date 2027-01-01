//! Changing a saved reply.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    saved_replies::{SavedReply, SavedReplyInput},
};
use uuid::Uuid;

use super::shared::{explain_taken, load_saved_reply};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Changes a saved reply.
pub async fn update_saved_reply(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: SavedReplyInput,
) -> ServiceResult<SavedReply> {
    actor.require(tickets::CONFIGURE)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_saved_reply(&mut tx, id).await?;
    let input = input.checked()?;
    db::saved_replies::update(&mut tx, id, &input)
        .await
        .map_err(explain_taken)?;
    let after = load_saved_reply(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::TicketSetting, id),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&after)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
