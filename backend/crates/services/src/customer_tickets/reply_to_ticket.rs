//! Answering in a ticket as a customer.

use chrono::Utc;
use domain::{
    access::{Actor, catalogue::tickets},
    shared::DomainError,
    tickets::{CustomerReplyInput, CustomerTicket, StatusGroup, TicketEntryInput},
};
use uuid::Uuid;

use super::shared::load_customer_ticket;
use crate::{
    AppContext, ServiceResult,
    ticket_settings::load_options,
    tickets::{record_ticket_change, type_of},
};

/// Adds a message of the customer. For some days after a ticket was closed, this
/// opens it again. Later it is refused, because the old team, cause and time
/// would say nothing about a new problem.
pub async fn reply_to_ticket(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    reply: CustomerReplyInput,
) -> ServiceResult<CustomerTicket> {
    actor.require(tickets::CREATE)?;
    let mut tx = ctx.pool.begin().await?;
    db::tickets::lock(&mut tx, id).await?;
    let ticket = load_customer_ticket(&mut tx, actor, id).await?;
    if let Some(code) = ticket.merged_into_code {
        return Err(
            DomainError::Conflict(format!("This ticket goes on as {code}. Answer there.")).into(),
        );
    }
    let entry = TicketEntryInput::reply(reply.body).checked(None)?;
    let before = db::tickets::find(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The ticket"))?;
    if before.status_group == StatusGroup::Resolved {
        if ticket.can_reply_until.is_none_or(|end| end < Utc::now()) {
            return Err(DomainError::Conflict(
                "This ticket was closed some time ago. Please raise a new one.".to_owned(),
            )
            .into());
        }
        let options = load_options(&mut tx).await?;
        let status_id = options.reopening_status(type_of(&options, before.type_id)?);
        db::tickets::set_status(&mut tx, id, status_id, &before.details).await?;
    }
    db::ticket_entries::insert(&mut tx, Uuid::now_v7(), id, actor.user_id, true, &entry).await?;
    db::tickets::set_awaits_reply(&mut tx, id, true).await?;
    let after = db::tickets::find(&mut tx, id).await?;
    record_ticket_change(&mut tx, actor, Some(&before), after.as_ref()).await?;
    let ticket = load_customer_ticket(&mut tx, actor, id).await?;
    tx.commit().await?;
    Ok(ticket)
}
