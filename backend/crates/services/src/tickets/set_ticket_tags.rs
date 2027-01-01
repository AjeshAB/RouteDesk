//! Choosing the tags of a ticket.

use domain::{
    access::{Actor, catalogue::tickets},
    tickets::{Ticket, checked_tags},
};
use uuid::Uuid;

use super::shared::{load_ticket, load_ticket_to_change, record_ticket_change};
use crate::{AppContext, ServiceResult};

/// Replaces the tags of a ticket.
pub async fn set_ticket_tags(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    tags: Vec<String>,
) -> ServiceResult<Ticket> {
    change_ticket_tags(ctx, actor, id, |_| tags).await
}

/// Works out new tags from the ticket as it is, while nobody else can change it.
pub(super) async fn change_ticket_tags(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    change: impl FnOnce(&Ticket) -> Vec<String>,
) -> ServiceResult<Ticket> {
    actor.require(tickets::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_ticket_to_change(&mut tx, actor, id).await?;
    let known = db::tickets::list_tags(&mut tx).await?;
    let tags = checked_tags(&change(&before), &known)?;
    db::tickets::set_tags(&mut tx, id, &tags).await?;
    let after = load_ticket(&mut tx, actor, id).await?;
    record_ticket_change(&mut tx, actor, Some(&before), Some(&after)).await?;
    tx.commit().await?;
    Ok(after)
}
