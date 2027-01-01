//! The `ticket_targets` table.

use domain::ticket_targets::{TicketTarget, TicketTargetInput};
use sqlx::PgConnection;
use uuid::Uuid;

/// Lists every target: the company's first, then those of types and projects.
pub async fn list(conn: &mut PgConnection) -> sqlx::Result<Vec<TicketTarget>> {
    let rows = sqlx::query!(
        r#"SELECT targets.id, targets.project_id, projects.name AS "project_name?",
                  targets.type_id, types.name AS "type_name?",
                  targets.priority_id, priorities.name AS "priority_name?",
                  targets.calendar_id, work_calendars.name AS calendar_name,
                  first_reply_minutes, resolution_minutes
           FROM ticket_targets AS targets
           JOIN work_calendars ON work_calendars.id = targets.calendar_id
           LEFT JOIN projects ON projects.id = targets.project_id
           LEFT JOIN ticket_types AS types ON types.id = targets.type_id
           LEFT JOIN ticket_priorities AS priorities ON priorities.id = targets.priority_id
           ORDER BY lower(projects.name) NULLS FIRST, types.position NULLS FIRST,
                    priorities.position NULLS LAST, targets.id"#
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| TicketTarget {
            id: row.id,
            project_name: row.project_name,
            type_name: row.type_name,
            priority_name: row.priority_name,
            calendar_name: row.calendar_name,
            input: TicketTargetInput {
                project_id: row.project_id,
                type_id: row.type_id,
                priority_id: row.priority_id,
                calendar_id: row.calendar_id,
                first_reply_minutes: row.first_reply_minutes,
                resolution_minutes: row.resolution_minutes,
            },
        })
        .collect())
}

/// Stores a new target.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    input: &TicketTargetInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO ticket_targets
             (id, project_id, type_id, priority_id, calendar_id, first_reply_minutes,
              resolution_minutes)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
        id,
        input.project_id,
        input.type_id,
        input.priority_id,
        input.calendar_id,
        input.first_reply_minutes,
        input.resolution_minutes
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed target.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    input: &TicketTargetInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE ticket_targets
         SET project_id = $2, type_id = $3, priority_id = $4, calendar_id = $5,
             first_reply_minutes = $6, resolution_minutes = $7
         WHERE id = $1",
        id,
        input.project_id,
        input.type_id,
        input.priority_id,
        input.calendar_id,
        input.first_reply_minutes,
        input.resolution_minutes
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes a target.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM ticket_targets WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}
