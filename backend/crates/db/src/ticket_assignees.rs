//! The `ticket_assignees` table, and who can be in it.

use domain::tickets::TicketCandidate;
use sqlx::PgConnection;
use uuid::Uuid;

/// Lists the staff who can work on tickets, by name: everyone who can log in and
/// see tickets, out of the given team if there is one.
pub async fn list_candidates(
    conn: &mut PgConnection,
    team_id: Option<Uuid>,
) -> sqlx::Result<Vec<TicketCandidate>> {
    sqlx::query_as!(
        TicketCandidate,
        r#"SELECT users.id, users.full_name,
                  (SELECT count(*) FROM ticket_assignees
                   JOIN tickets ON tickets.id = ticket_assignees.ticket_id
                   WHERE ticket_assignees.user_id = users.id
                     AND tickets.resolved_at IS NULL) AS "open_ticket_count!"
           FROM users
           WHERE users.is_active
             AND EXISTS (
                 SELECT 1 FROM user_access_roles
                 JOIN roles ON roles.id = user_access_roles.role_id
                 WHERE user_access_roles.user_id = users.id AND roles.portal = 'operations'
                   AND (roles.is_protected OR EXISTS (
                        SELECT 1 FROM role_permissions
                        WHERE role_id = roles.id AND permission = 'tickets.view')))
             AND ($1::uuid IS NULL OR EXISTS (
                 SELECT 1 FROM team_members WHERE team_id = $1 AND user_id = users.id))
           ORDER BY lower(users.full_name), users.id"#,
        team_id
    )
    .fetch_all(conn)
    .await
}

/// Replaces the people who work on a ticket.
pub async fn replace(
    conn: &mut PgConnection,
    ticket_id: Uuid,
    user_ids: &[Uuid],
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM ticket_assignees WHERE ticket_id = $1 AND user_id <> ALL ($2)",
        ticket_id,
        user_ids
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query!(
        "INSERT INTO ticket_assignees (ticket_id, user_id)
         SELECT $1, user_id FROM unnest($2::uuid[]) AS user_id
         ON CONFLICT DO NOTHING",
        ticket_id,
        user_ids
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Takes everyone off a ticket who is not in its team, after it changed teams.
pub async fn keep_team_members(conn: &mut PgConnection, ticket_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM ticket_assignees
         USING tickets
         WHERE ticket_assignees.ticket_id = $1 AND tickets.id = $1
           AND tickets.team_id IS NOT NULL
           AND NOT EXISTS (
               SELECT 1 FROM team_members
               WHERE team_members.team_id = tickets.team_id
                 AND team_members.user_id = ticket_assignees.user_id)",
        ticket_id
    )
    .execute(conn)
    .await?;
    Ok(())
}
