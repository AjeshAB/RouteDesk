//! The `ticket_statuses` table.

use domain::tickets::{TicketStatus, TicketStatusInput};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// Lists every status, in order.
pub async fn list(conn: &mut PgConnection) -> sqlx::Result<Vec<TicketStatus>> {
    let rows = sqlx::query!(
        "SELECT id, name, customer_name, colour, status_group, position, requires_note, required_fields, is_active
         FROM ticket_statuses ORDER BY position, lower(name)"
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(TicketStatus {
                id: row.id,
                input: TicketStatusInput {
                    name: row.name,
                    customer_name: row.customer_name,
                    colour: parse_stored(&row.colour)?,
                    group: parse_stored(&row.status_group)?,
                    position: row.position,
                    requires_note: row.requires_note,
                    required_fields: row.required_fields,
                    is_active: row.is_active,
                },
            })
        })
        .collect()
}

/// Stores a new status.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    input: &TicketStatusInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO ticket_statuses (id, name, customer_name, colour, status_group, position, requires_note, required_fields, is_active)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        id,
        input.name,
        input.customer_name,
        input.colour.as_str(),
        input.group.as_str(),
        input.position,
        input.requires_note,
        &input.required_fields,
        input.is_active
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed status.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    input: &TicketStatusInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE ticket_statuses
         SET name = $2, customer_name = $3, colour = $4, status_group = $5, position = $6, requires_note = $7, required_fields = $8, is_active = $9
         WHERE id = $1",
        id,
        input.name,
        input.customer_name,
        input.colour.as_str(),
        input.group.as_str(),
        input.position,
        input.requires_note,
        &input.required_fields,
        input.is_active
    )
    .execute(conn)
    .await?;
    Ok(())
}
