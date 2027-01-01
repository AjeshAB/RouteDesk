//! Reading what a customer and staff wrote to each other.

use domain::{
    access::{Actor, catalogue::tickets},
    tickets::CustomerReply,
};
use uuid::Uuid;

use super::shared::load_customer_ticket;
use crate::{AppContext, ServiceResult};

/// Lists the messages of a ticket, oldest first. Notes stay with staff.
pub async fn list_customer_replies(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<Vec<CustomerReply>> {
    actor.require(tickets::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    load_customer_ticket(&mut conn, actor, id).await?;
    Ok(db::customer_tickets::list_replies(&mut conn, id).await?)
}
