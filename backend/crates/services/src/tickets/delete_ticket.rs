//! Removing a ticket.

use domain::access::{Actor, catalogue::tickets};
use uuid::Uuid;

use super::shared::{load_ticket_to_change, record_ticket_change};
use crate::{AppContext, ServiceResult};

/// Removes a ticket with its timeline and files.
pub async fn delete_ticket(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require(tickets::DELETE)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_ticket_to_change(&mut tx, actor, id).await?;
    db::tickets::delete(&mut tx, id).await?;
    record_ticket_change(&mut tx, actor.into(), Some(&before), None).await?;
    tx.commit().await?;
    Ok(())
}
