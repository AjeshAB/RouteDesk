//! Finding somebody for a ticket that nobody has.

use domain::tickets::{StatusGroup, Ticket};
use sqlx::PgConnection;

use super::{settle_ticket::find, shared::record_ticket_change, tell_staff};
use crate::{ServiceResult, shared::Author};

/// Gives a ticket to a member of its team, in the way that the team chose. Does
/// nothing if somebody has it already, or if nobody is there.
pub(super) async fn share_ticket(conn: &mut PgConnection, ticket: &Ticket) -> ServiceResult<()> {
    let Some(team_id) = ticket.team_id else {
        return Ok(());
    };
    if !ticket.assignees.is_empty() || ticket.status_group == StatusGroup::Resolved {
        return Ok(());
    }
    let Some(user_id) = db::ticket_sharing::take_next(conn, team_id).await? else {
        return Ok(());
    };
    db::ticket_assignees::replace(conn, ticket.id, &[user_id]).await?;
    let after = find(conn, ticket.id).await?;
    record_ticket_change(conn, Author::ROUTEDESK, Some(ticket), Some(&after)).await?;
    tell_staff::about_change(conn, Author::ROUTEDESK, Some(ticket), &after).await
}
