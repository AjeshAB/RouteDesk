//! Saved replies, written out for one ticket.

use domain::{
    access::{Actor, catalogue::tickets},
    saved_replies::{SavedReply, SavedReplyInput, write_for_ticket},
};
use uuid::Uuid;

use crate::{AppContext, ServiceResult, tickets::load_ticket};

/// Lists every saved reply with its placeholders filled in for a ticket, so that
/// the person can read and change one before sending it.
pub async fn list_written_replies(
    ctx: &AppContext,
    actor: &Actor,
    ticket_id: Uuid,
) -> ServiceResult<Vec<SavedReply>> {
    actor.require(tickets::EDIT)?;
    let mut conn = ctx.pool.acquire().await?;
    let ticket = load_ticket(&mut conn, actor, ticket_id).await?;
    let me = db::users::find(&mut conn, actor.user_id).await?;
    let me = me.map(|user| user.full_name).unwrap_or_default();
    let replies = db::saved_replies::list(&mut conn).await?;
    Ok(replies
        .into_iter()
        .map(|reply| SavedReply {
            id: reply.id,
            input: SavedReplyInput {
                body: write_for_ticket(&reply.input.body, &ticket, &me),
                name: reply.input.name,
            },
        })
        .collect())
}
