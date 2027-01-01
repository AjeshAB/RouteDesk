//! The columns of `tickets` that say how much time is left.

use domain::tickets::{ClockedTicket, TicketClock, TicketDeadline};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// A clock with everything that decides how it goes on.
pub struct StoredClock {
    /// The clock as it was last worked out.
    pub clock: TicketClock,
    /// The ticket as it is now.
    pub ticket: ClockedTicket,
    /// The customer it is for.
    pub project_id: Option<Uuid>,
    /// Kind of work.
    pub type_id: Uuid,
    /// How urgent it is.
    pub priority_id: Uuid,
}

/// Loads the clock of a ticket.
pub async fn find(conn: &mut PgConnection, ticket_id: Uuid) -> sqlx::Result<Option<StoredClock>> {
    let row = sqlx::query!(
        "SELECT worked_seconds, clock_started_at, first_reply_warn_at, first_reply_due_at,
                resolution_warn_at, resolution_due_at, first_replied_at, resolved_at,
                is_for_customer, project_id, type_id, priority_id, ticket_statuses.status_group
         FROM tickets JOIN ticket_statuses ON ticket_statuses.id = tickets.status_id
         WHERE tickets.id = $1",
        ticket_id
    )
    .fetch_optional(conn)
    .await?;
    row.map(|row| {
        Ok(StoredClock {
            clock: TicketClock {
                worked_seconds: row.worked_seconds,
                started_at: row.clock_started_at,
                first_reply: TicketDeadline {
                    warn_at: row.first_reply_warn_at,
                    due_at: row.first_reply_due_at,
                },
                resolution: TicketDeadline {
                    warn_at: row.resolution_warn_at,
                    due_at: row.resolution_due_at,
                },
            },
            ticket: ClockedTicket {
                group: parse_stored(&row.status_group)?,
                is_for_customer: row.is_for_customer,
                first_replied_at: row.first_replied_at,
                resolved_at: row.resolved_at,
            },
            project_id: row.project_id,
            type_id: row.type_id,
            priority_id: row.priority_id,
        })
    })
    .transpose()
}

/// Stores a clock that was worked out again.
pub async fn update(
    conn: &mut PgConnection,
    ticket_id: Uuid,
    clock: &TicketClock,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE tickets
         SET worked_seconds = $2, clock_started_at = $3, first_reply_warn_at = $4,
             first_reply_due_at = $5, resolution_warn_at = $6, resolution_due_at = $7,
             clock_is_stale = FALSE
         WHERE id = $1",
        ticket_id,
        clock.worked_seconds,
        clock.started_at,
        clock.first_reply.warn_at,
        clock.first_reply.due_at,
        clock.resolution.warn_at,
        clock.resolution.due_at
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Notes that staff replied to the customer. Only the first time counts.
pub async fn note_first_reply(conn: &mut PgConnection, ticket_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE tickets SET first_replied_at = coalesce(first_replied_at, now()) WHERE id = $1",
        ticket_id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Notes that the clocks of all tickets that are not done have to be worked out
/// again, because a target or working hours changed.
pub async fn mark_all_stale(conn: &mut PgConnection) -> sqlx::Result<()> {
    sqlx::query!("UPDATE tickets SET clock_is_stale = TRUE WHERE resolved_at IS NULL")
        .execute(conn)
        .await?;
    Ok(())
}

/// Lists tickets whose clock has to be worked out again, and keeps others from
/// changing them. Those that somebody is changing now are left for later.
pub async fn take_stale(conn: &mut PgConnection, limit: i64) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        "SELECT id FROM tickets WHERE clock_is_stale LIMIT $1 FOR UPDATE SKIP LOCKED",
        limit
    )
    .fetch_all(conn)
    .await
}
