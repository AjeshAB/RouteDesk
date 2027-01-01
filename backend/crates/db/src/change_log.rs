//! The `change_log` table.

use domain::change_log::ChangeEntry;
use sqlx::PgConnection;

/// Adds a line. Call it in the same transaction as the change it describes.
pub async fn insert(conn: &mut PgConnection, entry: ChangeEntry) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO change_log (actor_id, entity_type, entity_id, action, changes)
         VALUES ($1, $2, $3, $4, $5)",
        entry.actor_id,
        entry.entity_type.as_str(),
        entry.entity_id,
        entry.action.as_str(),
        entry.changes.into_json(),
    )
    .execute(conn)
    .await?;
    Ok(())
}
