//! Following a ticket without working on it.

use domain::{
    access::{Actor, catalogue::tickets},
    tickets::Ticket,
};
use uuid::Uuid;

use super::shared::load_ticket;
use crate::{AppContext, ServiceResult};

/// Lets the person follow a ticket, or ends that.
///
/// This is a choice of the person about themselves, not a change to the ticket, so
/// the change log does not mention it.
pub async fn follow_ticket(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    is_following: bool,
) -> ServiceResult<Ticket> {
    actor.require(tickets::VIEW)?;
    let mut tx = ctx.pool.begin().await?;
    load_ticket(&mut tx, actor, id).await?;
    if is_following {
        db::ticket_watchers::insert(&mut tx, id, actor.user_id).await?;
    } else {
        db::ticket_watchers::delete(&mut tx, id, actor.user_id).await?;
    }
    let ticket = load_ticket(&mut tx, actor, id).await?;
    tx.commit().await?;
    Ok(ticket)
}
