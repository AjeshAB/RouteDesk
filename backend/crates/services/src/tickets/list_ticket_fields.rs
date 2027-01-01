//! Listing the fields of tickets.

use domain::{
    access::{Actor, catalogue::tickets},
    tickets::TicketField,
};

use super::search_scope::load_ticket_fields;
use crate::{AppContext, ServiceResult};

/// Lists what tickets can be filtered, sorted and grouped by.
pub async fn list_ticket_fields(
    ctx: &AppContext,
    actor: &Actor,
) -> ServiceResult<Vec<TicketField>> {
    actor.require_staff()?;
    actor.require(tickets::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(load_ticket_fields(&mut conn).await?.into_shown())
}
