//! Opening one ticket.

use domain::{
    access::{Actor, catalogue::tickets},
    tickets::Ticket,
};
use uuid::Uuid;

use super::shared::load_ticket;
use crate::{AppContext, ServiceResult};

/// Loads one ticket.
pub async fn get_ticket(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<Ticket> {
    actor.require(tickets::VIEW)?;
    load_ticket(&mut *ctx.pool.acquire().await?, actor, id).await
}
