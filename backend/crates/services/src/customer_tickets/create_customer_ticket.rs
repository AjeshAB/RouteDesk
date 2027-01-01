//! Raising a ticket as a customer.

use db::tickets::NewTicket;
use domain::{
    access::{Actor, catalogue::tickets},
    shared::DomainError,
    ticket_rules::RuleTrigger,
    tickets::{CustomerTicket, CustomerTicketInput, TicketInput},
};
use uuid::Uuid;

use super::shared::{load_asked_fields, load_customer_ticket};
use crate::{
    AppContext, ServiceResult,
    shared::require_customer,
    ticket_emails::email_customer,
    ticket_settings::load_options,
    tickets::{active_team, resolve_place, settle_ticket},
};

/// Raises a ticket about one of the customer's projects. Its type decides the
/// team and the priority.
pub async fn create_customer_ticket(
    ctx: &AppContext,
    actor: &Actor,
    input: CustomerTicketInput,
) -> ServiceResult<CustomerTicket> {
    actor.require(tickets::CREATE)?;
    require_customer(actor)?;
    let mut tx = ctx.pool.begin().await?;
    let options = load_options(&mut tx).await?;
    let ticket_type = options
        .types
        .iter()
        .find(|item| item.id == input.type_id)
        .filter(|item| item.input.is_active && item.input.is_for_customers)
        .ok_or_else(|| DomainError::field("type_id", "Choose one of the options."))?;
    let fields = load_asked_fields(&mut tx, &ticket_type.input).await?;
    let input = TicketInput {
        subject: input.subject,
        description: input.description,
        type_id: ticket_type.id,
        priority_id: ticket_type.input.default_priority_id,
        team_id: active_team(&mut tx, ticket_type.input.default_team_id).await?,
        project_id: input.project_id,
        location_id: input.location_id,
        link_id: input.link_id,
        is_for_customer: true,
        details: input.details,
    }
    .checked(&fields)?;
    let input = resolve_place(&mut tx, actor, input).await?;
    if input.project_id.is_none() {
        return Err(DomainError::field("project_id", "Choose what it is about.").into());
    }
    let user = db::users::find(&mut tx, actor.user_id)
        .await?
        .ok_or(DomainError::NotSignedIn)?;
    let id = Uuid::now_v7();
    let new = NewTicket {
        id,
        status_id: options.starting_status(ticket_type),
        created_by: Some(actor.user_id),
        follows_link: false,
        awaits_reply: true,
        email_addresses: vec![user.email],
        sender: None,
    };
    db::tickets::insert(&mut tx, new, &input).await?;
    let raised = settle_ticket(&mut tx, actor, RuleTrigger::Created, None, id).await?;
    email_customer::about_arrival(&mut tx, &raised).await?;
    let ticket = load_customer_ticket(&mut tx, actor, id).await?;
    tx.commit().await?;
    Ok(ticket)
}
