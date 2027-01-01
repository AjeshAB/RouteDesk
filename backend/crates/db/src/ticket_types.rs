//! The `ticket_types` table.

use domain::tickets::{StatusMove, TicketType, TicketTypeInput};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

use crate::stored::parse_stored;

/// Lists every type, in order.
pub async fn list(conn: &mut PgConnection) -> sqlx::Result<Vec<TicketType>> {
    let rows = sqlx::query!(
        r#"SELECT ticket_types.id, ticket_types.name, ticket_types.description, icon,
                  ticket_types.position, default_team_id, teams.name AS "team_name?",
                  default_priority_id, ticket_priorities.name AS priority_name, status_ids,
                  moves AS "moves: Json<Vec<StatusMove>>", hidden_fields, is_for_customers, ticket_types.is_active
           FROM ticket_types
           JOIN ticket_priorities ON ticket_priorities.id = default_priority_id
           LEFT JOIN teams ON teams.id = default_team_id
           ORDER BY ticket_types.position, lower(ticket_types.name)"#
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(TicketType {
                id: row.id,
                default_team_name: row.team_name,
                default_priority_name: row.priority_name,
                input: TicketTypeInput {
                    name: row.name,
                    description: row.description,
                    icon: parse_stored(&row.icon)?,
                    position: row.position,
                    default_team_id: row.default_team_id,
                    default_priority_id: row.default_priority_id,
                    status_ids: row.status_ids,
                    moves: row.moves.0,
                    hidden_fields: row.hidden_fields,
                    is_for_customers: row.is_for_customers,
                    is_active: row.is_active,
                },
            })
        })
        .collect()
}

/// Names the types in use whose new tickets go to this team.
pub async fn names_by_default_team(
    conn: &mut PgConnection,
    team_id: Uuid,
) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar!(
        "SELECT name FROM ticket_types WHERE default_team_id = $1 AND is_active ORDER BY position",
        team_id
    )
    .fetch_all(conn)
    .await
}

/// Stores a new type.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    input: &TicketTypeInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO ticket_types
             (id, name, description, icon, position, default_team_id, default_priority_id,
              status_ids, moves, hidden_fields, is_active, is_for_customers)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
        id,
        input.name,
        input.description,
        input.icon.as_str(),
        input.position,
        input.default_team_id,
        input.default_priority_id,
        &input.status_ids,
        Json(&input.moves) as _,
        &input.hidden_fields,
        input.is_active,
        input.is_for_customers
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed type.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    input: &TicketTypeInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE ticket_types
         SET name = $2, description = $3, icon = $4, position = $5, default_team_id = $6,
             default_priority_id = $7, status_ids = $8, moves = $9, hidden_fields = $10,
             is_active = $11, is_for_customers = $12
         WHERE id = $1",
        id,
        input.name,
        input.description,
        input.icon.as_str(),
        input.position,
        input.default_team_id,
        input.default_priority_id,
        &input.status_ids,
        Json(&input.moves) as _,
        &input.hidden_fields,
        input.is_active,
        input.is_for_customers
    )
    .execute(conn)
    .await?;
    Ok(())
}
