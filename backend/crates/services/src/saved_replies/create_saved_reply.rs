//! Adding a saved reply.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    saved_replies::{SavedReply, SavedReplyInput},
};
use uuid::Uuid;

use super::shared::{explain_taken, load_saved_reply};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Adds a saved reply.
pub async fn create_saved_reply(
    ctx: &AppContext,
    actor: &Actor,
    input: SavedReplyInput,
) -> ServiceResult<SavedReply> {
    actor.require(tickets::CONFIGURE)?;
    let id = Uuid::now_v7();
    let mut tx = ctx.pool.begin().await?;
    let input = input.checked()?;
    db::saved_replies::insert(&mut tx, id, &input)
        .await
        .map_err(explain_taken)?;
    let created = load_saved_reply(&mut tx, id).await?;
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
