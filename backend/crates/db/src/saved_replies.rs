//! The `saved_replies` table.

use domain::saved_replies::{SavedReply, SavedReplyInput};
use sqlx::PgConnection;
use uuid::Uuid;

/// Lists every saved reply, by name.
pub async fn list(conn: &mut PgConnection) -> sqlx::Result<Vec<SavedReply>> {
    let rows = sqlx::query!("SELECT id, name, body FROM saved_replies ORDER BY lower(name)")
        .fetch_all(conn)
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| SavedReply {
            id: row.id,
            input: SavedReplyInput {
                name: row.name,
                body: row.body,
            },
        })
        .collect())
}

/// Stores a new saved reply.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    input: &SavedReplyInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO saved_replies (id, name, body) VALUES ($1, $2, $3)",
        id,
        input.name,
        input.body
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed saved reply.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    input: &SavedReplyInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE saved_replies SET name = $2, body = $3 WHERE id = $1",
        id,
        input.name,
        input.body
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes a saved reply. What was sent with it stays.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM saved_replies WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}
