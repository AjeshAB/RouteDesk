//! Choosing who works on a ticket.

use domain::{
    access::{Actor, catalogue::tickets},
    shared::DomainError,
    teams::TeamPosition,
    tickets::{Assignment, Ticket},
};
use uuid::Uuid;

use super::shared::{load_ticket, load_ticket_to_change, record_ticket_change};
use crate::{AppContext, ServiceResult};

/// Replaces the people who work on a ticket. See [`Assignment`] for who may.
pub async fn assign_ticket(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    mut user_ids: Vec<Uuid>,
) -> ServiceResult<Ticket> {
    actor.require_any(&[tickets::EDIT, tickets::ASSIGN])?;
    user_ids.sort_unstable();
    user_ids.dedup();
    let mut tx = ctx.pool.begin().await?;
    let before = load_ticket_to_change(&mut tx, actor, id).await?;
    let mut assigned: Vec<Uuid> = before.assignees.iter().map(|person| person.id).collect();
    assigned.sort_unstable();
    let is_lead = match before.team_id {
        Some(team_id) => db::teams::list_members(&mut tx, team_id)
            .await?
            .iter()
            .any(|member| member.user_id == actor.user_id && member.position == TeamPosition::Lead),
        None => false,
    };
    let assignment = Assignment {
        before: &assigned,
        after: &user_ids,
        has_team: before.team_id.is_some(),
        is_lead,
    };
    assignment.require_allowed(actor)?;

    let candidates = db::ticket_assignees::list_candidates(&mut tx, before.team_id).await?;
    // Whoever takes a ticket may be from another team.
    let fits = |id| id == actor.user_id || candidates.iter().any(|person| person.id == id);
    if !assignment.added().all(fits) {
        return Err(DomainError::field(
            "user_ids",
            "Choose people from the team of this ticket who can see tickets.",
        )
        .into());
    }
    db::ticket_assignees::replace(&mut tx, id, &user_ids).await?;
    db::tickets::touch(&mut tx, id).await?;
    let after = load_ticket(&mut tx, actor, id).await?;
    record_ticket_change(&mut tx, actor, Some(&before), Some(&after)).await?;
    tx.commit().await?;
    Ok(after)
}
