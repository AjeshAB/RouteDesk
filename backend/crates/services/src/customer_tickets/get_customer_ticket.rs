//! Opening a ticket as a customer.

use domain::{
    access::{Actor, catalogue::tickets},
    tickets::CustomerTicket,
};
use uuid::Uuid;

use super::shared::load_customer_ticket;
use crate::{AppContext, ServiceResult};

/// Loads one ticket of this customer.
pub async fn get_customer_ticket(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<CustomerTicket> {
    actor.require(tickets::VIEW)?;
    load_customer_ticket(&mut *ctx.pool.acquire().await?, actor, id).await
}
