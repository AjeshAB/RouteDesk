//! The `ticket_watchers` table: people who follow tickets.

use sqlx::PgConnection;
use uuid::Uuid;

/// Lets a person follow a ticket.
pub async fn insert(conn: &mut PgConnection, ticket_id: Uuid, user_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO ticket_watchers (ticket_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        ticket_id,
        user_id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Ends that.
pub async fn delete(conn: &mut PgConnection, ticket_id: Uuid, user_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM ticket_watchers WHERE ticket_id = $1 AND user_id = $2",
        ticket_id,
        user_id
    )
    .execute(conn)
    .await?;
    Ok(())
}
