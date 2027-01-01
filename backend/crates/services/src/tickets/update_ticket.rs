//! Changing a ticket.

use domain::{
    access::{Actor, catalogue::tickets},
    shared::DomainError,
    tickets::{Ticket, TicketInput, check_required_details},
};
use uuid::Uuid;

use super::shared::{
    check_input, load_ticket, load_ticket_to_change, load_type_fields, record_ticket_change,
    type_of,
};
use crate::{AppContext, ServiceResult, ticket_settings::load_options};

/// Changes what a ticket says. Passing it to another team takes off everyone who
/// is not in that team.
pub async fn update_ticket(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: TicketInput,
) -> ServiceResult<Ticket> {
    revise_ticket(ctx, actor, id, |current| *current = input).await
}

/// Changes part of what a ticket says, starting from what it says now, while
/// nobody else can change it.
pub(super) async fn revise_ticket(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    revise: impl FnOnce(&mut TicketInput),
) -> ServiceResult<Ticket> {
    actor.require(tickets::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_ticket_to_change(&mut tx, actor, id).await?;
    let mut input = before.to_input();
    revise(&mut input);
    let options = load_options(&mut tx).await?;
    let input = check_input(&mut tx, actor, &options, input, Some(&before)).await?;
    let status = options
        .statuses
        .iter()
        .find(|status| status.id == before.status_id)
        .ok_or(DomainError::NotFound("The status"))?;
    // What was needed to close a ticket cannot be emptied afterwards.
    let fields = load_type_fields(&mut tx, type_of(&options, input.type_id)?).await?;
    check_required_details(status, &fields, &input.details)?;

    db::tickets::update(&mut tx, id, &input).await?;
    if before.project_id.is_some() && input.project_id != before.project_id {
        // The next customer must not read what was written for the last one.
        db::tickets::hide_from_customers(&mut tx, id).await?;
    }
    if input.team_id != before.team_id {
        db::ticket_assignees::keep_team_members(&mut tx, id).await?;
    }
    let after = load_ticket(&mut tx, actor, id).await?;
    record_ticket_change(&mut tx, actor, Some(&before), Some(&after)).await?;
    tx.commit().await?;
    Ok(after)
}
