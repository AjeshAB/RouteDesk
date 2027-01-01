//! The `ticket_entries` table, and the timeline that it shares with the change log.

use domain::{
    change_log::EntityType,
    shared::PageRequest,
    tickets::{
        EntryEmails, TicketEntry, TicketEntryInput, TimelineChange, TimelineItem, TimelineStep,
    },
};
use sqlx::PgConnection;
use sqlx::types::JsonValue;
use uuid::Uuid;

use crate::stored::parse_stored;

/// Lists what people wrote about a ticket and what changed, newest first, and
/// counts it all. Steps of its link and alerts about that link are part of the
/// story while the ticket is open.
pub async fn list_timeline(
    conn: &mut PgConnection,
    ticket_id: Uuid,
    page: PageRequest,
) -> sqlx::Result<(Vec<TimelineItem>, i64)> {
    let rows = sqlx::query!(
        r#"SELECT items.key AS "key!", coalesce(users.full_name, items.sender) AS "actor_name?", items.sender,
                  items.created_at AS "created_at!", items.entry_id,
                  items.type_id, ticket_entry_types.name AS "type_name?", items.body,
                  items.duration_minutes, items.actor_id, items.edited_at,
                  items.action, items.changes, items.is_public, items.is_from_customer,
                  items.from_stage, items.to_stage, items.note, items.alert,
                  items.rule_name, emails.sent, emails.waiting, emails.failed,
                  count(*) OVER () AS "total!"
           FROM (
               SELECT 'entry-' || id AS key, id AS entry_id, author_id AS actor_id, created_at,
                      type_id, body, duration_minutes, edited_at,
                      NULL AS action, NULL::jsonb AS changes, 0::bigint AS line,
                      is_public, is_from_customer, NULL AS from_stage, NULL AS to_stage,
                      NULL AS note, NULL AS alert, rule_name, sender
               FROM ticket_entries WHERE ticket_id = $1
               UNION ALL
               SELECT 'change-' || id, NULL, actor_id, created_at,
                      NULL, NULL, NULL, NULL, action, changes, id,
                      NULL, NULL, NULL, NULL, NULL, NULL, rule_name, NULL
               FROM change_log WHERE entity_type = $2 AND entity_id = $1
               UNION ALL
               SELECT 'step-' || events.id, NULL, actor_id, events.created_at,
                      NULL, NULL, NULL, NULL, NULL, NULL, events.id,
                      NULL, NULL, from_stage, to_stage, note, NULL, NULL, NULL
               FROM link_stage_events AS events
               JOIN tickets ON tickets.link_id = events.link_id
               WHERE tickets.id = $1 AND events.created_at >= tickets.created_at
                 AND events.created_at <= coalesce(tickets.resolved_at, now())
               UNION ALL
               SELECT 'alert-' || alerts.id, NULL, NULL, opened_at,
                      NULL, NULL, NULL, NULL, NULL, NULL, 0,
                      NULL, NULL, NULL, NULL, NULL, alerts.subject, NULL, NULL
               FROM alerts
               JOIN tickets ON tickets.link_id = alerts.link_id
               WHERE tickets.id = $1 AND invoice_id IS NULL AND alerts.ticket_id IS NULL
                 AND opened_at >= tickets.created_at
                 AND opened_at <= coalesce(tickets.resolved_at, now())
           ) AS items
           LEFT JOIN users ON users.id = items.actor_id
           LEFT JOIN ticket_entry_types ON ticket_entry_types.id = items.type_id
           LEFT JOIN LATERAL (
               SELECT count(*) FILTER (WHERE sent_at IS NOT NULL) AS sent,
                      count(*) FILTER (WHERE sent_at IS NULL AND failed_at IS NULL) AS waiting,
                      count(*) FILTER (WHERE failed_at IS NOT NULL) AS failed
               FROM ticket_emails WHERE ticket_emails.entry_id = items.entry_id
           ) AS emails ON TRUE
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
        .map(|row| {
            let step = match row.to_stage {
                Some(to) => Some(TimelineStep {
                    from_stage: row.from_stage.as_deref().map(parse_stored).transpose()?,
                    to_stage: parse_stored(&to)?,
                    note: row.note,
                }),
                None => None,
            };
            Ok(TimelineItem {
                key: row.key,
                actor_name: row.actor_name,
                rule_name: row.rule_name,
                created_at: row.created_at,
                entry: row.entry_id.map(|id| TicketEntry {
                    id,
                    type_id: row.type_id,
                    type_name: row.type_name,
                    body: row.body.unwrap_or_default(),
                    duration_minutes: row.duration_minutes,
                    author_id: row.actor_id,
                    is_public: row.is_public.unwrap_or_default(),
                    is_from_customer: row.is_from_customer.unwrap_or_default(),
                    edited_at: row.edited_at,
                    sender: row.sender,
                    emails: EntryEmails {
                        sent: row.sent.unwrap_or_default(),
                        waiting: row.waiting.unwrap_or_default(),
                        failed: row.failed.unwrap_or_default(),
                    },
                }),
                change: row.action.map(|action| TimelineChange {
                    action,
                    changes: row.changes.unwrap_or(JsonValue::Null),
                }),
                step,
                alert: row.alert,
            })
        })
        .collect::<sqlx::Result<_>>()?;
    Ok((items, total))
}

/// Loads one entry and the id of its ticket.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<(TicketEntry, Uuid)>> {
    let row = sqlx::query!(
        r#"SELECT ticket_entries.id, ticket_id, type_id, ticket_entry_types.name AS "type_name?",
                  body, duration_minutes, author_id, edited_at, is_public, is_from_customer,
                  sender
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
            is_public: row.is_public,
            is_from_customer: row.is_from_customer,
            edited_at: row.edited_at,
            sender: row.sender,
            emails: EntryEmails::default(),
        };
        (entry, row.ticket_id)
    }))
}

/// Who writes an entry. Nobody in particular stands for RouteDesk itself.
#[derive(Debug, Clone, Copy, Default)]
pub struct EntryAuthor<'a> {
    /// The person.
    pub user_id: Option<Uuid>,
    /// The ticket rule.
    pub rule_name: Option<&'a str>,
    /// Name and address of somebody who writes by email.
    pub sender: Option<&'a str>,
    /// Whether the person is the customer.
    pub is_customer: bool,
}

/// Stores a new entry.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    ticket_id: Uuid,
    author: EntryAuthor<'_>,
    input: &TicketEntryInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO ticket_entries
             (id, ticket_id, type_id, body, duration_minutes, author_id, is_public,
              is_from_customer, rule_name, sender)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        id,
        ticket_id,
        input.type_id,
        input.body,
        input.duration_minutes,
        author.user_id,
        input.is_public,
        author.is_customer,
        author.rule_name,
        author.sender
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a corrected entry. Who sees it stays as it was.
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
