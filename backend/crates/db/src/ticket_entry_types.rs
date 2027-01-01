//! The `ticket_entry_types` table.

use domain::tickets::{TicketEntryType, TicketEntryTypeInput};
use sqlx::PgConnection;
use uuid::Uuid;

/// Lists every kind of entry, in order.
pub async fn list(conn: &mut PgConnection) -> sqlx::Result<Vec<TicketEntryType>> {
    let rows = sqlx::query!(
        "SELECT id, name, position, has_duration, is_active
         FROM ticket_entry_types ORDER BY position, lower(name)"
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(TicketEntryType {
                id: row.id,
                input: TicketEntryTypeInput {
                    name: row.name,
                    position: row.position,
                    has_duration: row.has_duration,
                    is_active: row.is_active,
                },
            })
        })
        .collect()
}

/// Stores a new kind of entry.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    input: &TicketEntryTypeInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO ticket_entry_types (id, name, position, has_duration, is_active)
         VALUES ($1, $2, $3, $4, $5)",
        id,
        input.name,
        input.position,
        input.has_duration,
        input.is_active
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed kind of entry.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    input: &TicketEntryTypeInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE ticket_entry_types
         SET name = $2, position = $3, has_duration = $4, is_active = $5
         WHERE id = $1",
        id,
        input.name,
        input.position,
        input.has_duration,
        input.is_active
    )
    .execute(conn)
    .await?;
    Ok(())
}
