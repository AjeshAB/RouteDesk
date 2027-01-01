//! The `ticket_priorities` table.

use domain::tickets::{TicketPriority, TicketPriorityInput};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// Lists every priority, in order.
pub async fn list(conn: &mut PgConnection) -> sqlx::Result<Vec<TicketPriority>> {
    let rows = sqlx::query!(
        "SELECT id, name, colour, position, is_active
         FROM ticket_priorities ORDER BY position, lower(name)"
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(TicketPriority {
                id: row.id,
                input: TicketPriorityInput {
                    name: row.name,
                    colour: parse_stored(&row.colour)?,
                    position: row.position,
                    is_active: row.is_active,
                },
            })
        })
        .collect()
}

/// Stores a new priority.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    input: &TicketPriorityInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO ticket_priorities (id, name, colour, position, is_active)
         VALUES ($1, $2, $3, $4, $5)",
        id,
        input.name,
        input.colour.as_str(),
        input.position,
        input.is_active
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed priority.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    input: &TicketPriorityInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE ticket_priorities
         SET name = $2, colour = $3, position = $4, is_active = $5
         WHERE id = $1",
        id,
        input.name,
        input.colour.as_str(),
        input.position,
        input.is_active
    )
    .execute(conn)
    .await?;
    Ok(())
}
