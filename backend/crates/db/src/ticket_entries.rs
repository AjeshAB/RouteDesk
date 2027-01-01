//! The `ticket_entries` table, and the timeline that it shares with the change log.

use domain::{
    change_log::EntityType,
    shared::PageRequest,
    tickets::{TicketEntry, TicketEntryInput, TimelineChange, TimelineItem},
};
use sqlx::PgConnection;
use sqlx::types::JsonValue;
use uuid::Uuid;

/// Lists what people wrote about a ticket and what changed, newest first, and
/// counts it all.
pub async fn list_timeline(
    conn: &mut PgConnection,
    ticket_id: Uuid,
    page: PageRequest,
) -> sqlx::Result<(Vec<TimelineItem>, i64)> {
    let rows = sqlx::query!(
        r#"SELECT items.key AS "key!", users.full_name AS "actor_name?",
                  items.created_at AS "created_at!", items.entry_id,
                  items.type_id, ticket_entry_types.name AS "type_name?", items.body,
                  items.duration_minutes, items.actor_id, items.edited_at,
                  items.action, items.changes, count(*) OVER () AS "total!"
           FROM (
               SELECT 'entry-' || id AS key, id AS entry_id, author_id AS actor_id, created_at,
                      type_id, body, duration_minutes, edited_at,
                      NULL AS action, NULL::jsonb AS changes, 0::bigint AS line
               FROM ticket_entries WHERE ticket_id = $1
               UNION ALL
               SELECT 'change-' || id, NULL, actor_id, created_at,
                      NULL, NULL, NULL, NULL, action, changes, id
               FROM change_log WHERE entity_type = $2 AND entity_id = $1
           ) AS items
           LEFT JOIN users ON users.id = items.actor_id
           LEFT JOIN ticket_entry_types ON ticket_entry_types.id = items.type_id
           ORDER BY items.created_at DESC, items.line DESC, items.key
           LIMIT $3 OFFSET $4"#,
        ticket_id,
        EntityType::Ticket.as_str(),
        page.limit(),
        page.offset()
    )
    .fetch_all(conn)
    .await?;
    let total = rows.first().map_or(0, |row| row.total);
    let items = rows
        .into_iter()
        .map(|row| TimelineItem {
            key: row.key,
            actor_name: row.actor_name,
            created_at: row.created_at,
            entry: row.entry_id.map(|id| TicketEntry {
                id,
                type_id: row.type_id,
                type_name: row.type_name,
                body: row.body.unwrap_or_default(),
                duration_minutes: row.duration_minutes,
                author_id: row.actor_id,
                edited_at: row.edited_at,
            }),
            change: row.action.map(|action| TimelineChange {
                action,
                changes: row.changes.unwrap_or(JsonValue::Null),
            }),
        })
        .collect();
    Ok((items, total))
}

/// Loads one entry and the id of its ticket.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<(TicketEntry, Uuid)>> {
    let row = sqlx::query!(
        r#"SELECT ticket_entries.id, ticket_id, type_id, ticket_entry_types.name AS "type_name?",
                  body, duration_minutes, author_id, edited_at
           FROM ticket_entries
           LEFT JOIN ticket_entry_types ON ticket_entry_types.id = type_id
           WHERE ticket_entries.id = $1"#,
        id
    )
    .fetch_optional(conn)
    .await?;
    Ok(row.map(|row| {
        let entry = TicketEntry {
            id: row.id,
            type_id: row.type_id,
            type_name: row.type_name,
            body: row.body,
            duration_minutes: row.duration_minutes,
            author_id: row.author_id,
            edited_at: row.edited_at,
        };
        (entry, row.ticket_id)
    }))
}

/// Stores a new entry.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    ticket_id: Uuid,
    author_id: Uuid,
    input: &TicketEntryInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO ticket_entries (id, ticket_id, type_id, body, duration_minutes, author_id)
         VALUES ($1, $2, $3, $4, $5, $6)",
        id,
        ticket_id,
        input.type_id,
        input.body,
        input.duration_minutes,
        author_id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a corrected entry.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    input: &TicketEntryInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE ticket_entries
         SET type_id = $2, body = $3, duration_minutes = $4, edited_at = now()
         WHERE id = $1",
        id,
        input.type_id,
        input.body,
        input.duration_minutes
    )
    .execute(conn)
    .await?;
    Ok(())
}
