//! The `change_log` table.

use domain::{
    change_log::{ChangeEntry, EntityType, HistoryEntry},
    shared::PageRequest,
};
use sqlx::PgConnection;
use uuid::Uuid;

/// Adds a line. Call it in the same transaction as the change it describes.
pub async fn insert(conn: &mut PgConnection, entry: ChangeEntry) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO change_log (actor_id, entity_type, entity_id, action, changes, rule_name)
         VALUES ($1, $2, $3, $4, $5, $6)",
        entry.actor_id,
        entry.entity_type.as_str(),
        entry.entity_id,
        entry.action.as_str(),
        entry.changes.into_json(),
        entry.rule_name,
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Lists the changes of one record, newest first, and counts them all.
pub async fn list(
    conn: &mut PgConnection,
    entity_type: EntityType,
    entity_id: Uuid,
    page: PageRequest,
) -> sqlx::Result<(Vec<HistoryEntry>, i64)> {
    let rows = sqlx::query!(
        r#"SELECT change_log.id, users.full_name AS "actor_name?", action, changes,
                  change_log.created_at, count(*) OVER () AS "total!"
           FROM change_log
           LEFT JOIN users ON users.id = change_log.actor_id
           WHERE entity_type = $1 AND entity_id = $2
           ORDER BY change_log.id DESC
           LIMIT $3 OFFSET $4"#,
        entity_type.as_str(),
        entity_id,
        page.limit(),
        page.offset()
    )
    .fetch_all(conn)
    .await?;
    let total = rows.first().map_or(0, |row| row.total);
    let entries = rows
        .into_iter()
        .map(|row| HistoryEntry {
            id: row.id,
            actor_name: row.actor_name,
            action: row.action,
            changes: row.changes,
            created_at: row.created_at,
        })
        .collect();
    Ok((entries, total))
}
