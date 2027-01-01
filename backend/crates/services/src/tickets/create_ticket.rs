//! Raising a ticket.

use domain::{
    access::{Actor, catalogue::tickets},
    tickets::{Ticket, TicketInput},
};
use uuid::Uuid;

use super::shared::{check_input, load_ticket, record_ticket_change, type_of};
use crate::{AppContext, ServiceResult, ticket_settings::load_options};

/// Raises a ticket. Nobody is assigned to it yet.
pub async fn create_ticket(
    ctx: &AppContext,
    actor: &Actor,
    input: TicketInput,
) -> ServiceResult<Ticket> {
    actor.require_staff()?;
    actor.require(tickets::CREATE)?;
    let id = Uuid::now_v7();
    let mut tx = ctx.pool.begin().await?;
    let options = load_options(&mut tx).await?;
    let input = check_input(&mut tx, actor, &options, input, None).await?;
    let status_id = options.starting_status(type_of(&options, input.type_id)?);
    db::tickets::insert(&mut tx, id, &input, status_id, actor.user_id).await?;
    let created = load_ticket(&mut tx, actor, id).await?;
    record_ticket_change(&mut tx, actor, None, Some(&created)).await?;
    tx.commit().await?;
    Ok(created)
}
