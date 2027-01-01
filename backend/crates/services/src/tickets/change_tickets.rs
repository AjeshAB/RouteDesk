//! Changing several tickets at once.

use domain::{
    access::{Actor, catalogue::tickets},
    fields::RecordKind,
    shared::{DomainError, FieldErrors},
    tickets::{StatusChange, Ticket, TicketChange, TicketProblem, TicketsChange, TicketsChanged},
};
use uuid::Uuid;

use super::{
    assign_ticket, change_ticket_status, set_ticket_tags::change_ticket_tags, shared::load_ticket,
    update_ticket::revise_ticket,
};
use crate::{AppContext, ServiceError, ServiceResult, shared::load_fields};

/// Changes several tickets in the same way.
///
/// Each ticket follows its own rules and is saved on its own, so one that cannot
/// change does not hold up the others. The answer names those.
pub async fn change_tickets(
    ctx: &AppContext,
    actor: &Actor,
    change: TicketsChange,
) -> ServiceResult<TicketsChanged> {
    actor.require_any(&[tickets::EDIT, tickets::ASSIGN])?;
    let TicketsChange { ticket_ids, change } = change.checked()?;
    let mut result = TicketsChanged::default();
    for id in ticket_ids {
        let found = {
            let mut conn = ctx.pool.acquire().await?;
            load_ticket(&mut conn, actor, id).await
        };
        let (code, outcome) = match found {
            Ok(ticket) => {
                let outcome = change_one(ctx, actor, &ticket, &change).await;
                (Some(ticket.code), outcome)
            }
            Err(error) => (None, Err(error)),
        };
        match outcome {
            Ok(()) => result.changed_count += 1,
            Err(ServiceError::Domain(error)) => result.problems.push(TicketProblem {
                ticket_id: id,
                code,
                message: explain(ctx, error).await?,
            }),
            Err(error) => return Err(error),
        }
    }
    Ok(result)
}

/// Changes one of the tickets, by the same rules as on its own page.
async fn change_one(
    ctx: &AppContext,
    actor: &Actor,
    ticket: &Ticket,
    change: &TicketChange,
) -> ServiceResult<()> {
    let id: Uuid = ticket.id;
    match change.clone() {
        TicketChange::Status {
            status_id,
            note,
            details,
        } => {
            // Nothing to do for those that have it already.
            if ticket.status_id != status_id {
                let change = StatusChange {
                    from_status_id: ticket.status_id,
                    to_status_id: status_id,
                    note,
                    details,
                };
                change_ticket_status(ctx, actor, id, change).await?;
            }
        }
        TicketChange::Priority { priority_id } => {
            revise_ticket(ctx, actor, id, |input| input.priority_id = priority_id).await?;
        }
        TicketChange::Type { type_id } => {
            revise_ticket(ctx, actor, id, |input| input.type_id = type_id).await?;
        }
        TicketChange::Team { team_id } => {
            revise_ticket(ctx, actor, id, |input| input.team_id = team_id).await?;
        }
        TicketChange::Details { details } => {
            revise_ticket(ctx, actor, id, |input| {
                input.details = std::mem::take(&mut input.details).merged(details);
            })
            .await?;
        }
        TicketChange::Assignees { user_ids } => {
            assign_ticket(ctx, actor, id, user_ids).await?;
        }
        TicketChange::AddTags { tags } => {
            change_ticket_tags(ctx, actor, id, |before| {
                before.tags.iter().cloned().chain(tags).collect()
            })
            .await?;
        }
        TicketChange::RemoveTags { tags } => {
            change_ticket_tags(ctx, actor, id, |before| {
                let stays = |tag: &&String| !tags.contains(tag);
                before.tags.iter().filter(stays).cloned().collect()
            })
            .await?;
        }
    }
    Ok(())
}

/// Puts a problem in one sentence. There is no form here in which fields could
/// be highlighted, so each message names its field.
async fn explain(ctx: &AppContext, error: DomainError) -> ServiceResult<String> {
    let DomainError::Validation(problems) = error else {
        return Ok(error.to_string());
    };
    let mut conn = ctx.pool.acquire().await?;
    let fields = load_fields(&mut conn, RecordKind::Ticket).await?;
    let named = |problems: FieldErrors| {
        problems
            .into_iter()
            .map(|(key, message)| match fields.find(&key) {
                Some(field) => format!("{}: {message}", field.label),
                None => message,
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    Ok(named(problems))
}
