//! Raising a ticket.

use db::tickets::NewTicket;
use domain::{
    access::{Actor, catalogue::tickets},
    ticket_rules::RuleTrigger,
    tickets::{Ticket, TicketInput, can_follow},
};
use uuid::Uuid;

use super::{
    settle_ticket::settle_ticket,
    shared::{check_input, type_of},
};
use crate::{AppContext, ServiceResult, links::load_link, ticket_settings::load_options};

/// Raises a ticket. Its team decides whether somebody gets it at once.
///
/// A ticket for a new connection follows its link if that is not live yet, as if
/// it had been raised together with the link.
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
    let is_connection = options.settings.input.connection_type_id == Some(input.type_id);
    let follows_link = match input.link_id {
        Some(link_id) if is_connection => {
            can_follow(load_link(&mut tx, actor, link_id).await?.stage)
        }
        _ => false,
    };
    let new = NewTicket {
        id,
        status_id,
        created_by: Some(actor.user_id),
        follows_link,
        awaits_reply: false,
        email_addresses: Vec::new(),
        sender: None,
    };
    db::tickets::insert(&mut tx, new, &input).await?;
    let created = settle_ticket(&mut tx, actor, RuleTrigger::Created, None, id).await?;
    tx.commit().await?;
    Ok(created)
}
