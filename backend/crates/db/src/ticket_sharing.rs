//! Finding the member of a team who gets the next ticket.

use sqlx::PgConnection;
use uuid::Uuid;

/// Finds who gets the next ticket of a team, and remembers that they got one.
/// Empty if the team shares out by hand, or if nobody is there.
///
/// Only people who can log in and see tickets count.
pub async fn take_next(conn: &mut PgConnection, team_id: Uuid) -> sqlx::Result<Option<Uuid>> {
    // Two new tickets at once must not go to the same person in turn.
    sqlx::query!("SELECT id FROM teams WHERE id = $1 FOR UPDATE", team_id)
        .fetch_optional(&mut *conn)
        .await?;
    sqlx::query_scalar!(
        "UPDATE team_members SET last_given_at = clock_timestamp()
         WHERE team_id = $1 AND user_id = (
             SELECT members.user_id
             FROM team_members AS members
             JOIN teams ON teams.id = members.team_id
             JOIN users ON users.id = members.user_id AND users.is_active
             WHERE members.team_id = $1 AND teams.is_active AND teams.sharing <> 'by_hand'
               AND (teams.shares_with_leads OR members.position = 'employee')
               AND NOT (teams.skips_away AND EXISTS (
                   SELECT 1 FROM staff_absences
                   WHERE staff_absences.user_id = members.user_id
                     AND (back_at IS NULL OR back_at > now())))
               AND EXISTS (
                   SELECT 1 FROM user_access_roles
                   JOIN roles ON roles.id = user_access_roles.role_id
                   WHERE user_access_roles.user_id = members.user_id
                     AND roles.portal = 'operations'
                     AND (roles.is_protected OR EXISTS (
                          SELECT 1 FROM role_permissions
                          WHERE role_id = roles.id AND permission = 'tickets.view')))
             ORDER BY CASE teams.sharing WHEN 'fewest_open' THEN (
                          SELECT count(*) FROM ticket_assignees
                          JOIN tickets ON tickets.id = ticket_assignees.ticket_id
                          WHERE ticket_assignees.user_id = members.user_id
                            AND tickets.resolved_at IS NULL) END,
                      members.last_given_at NULLS FIRST, lower(users.full_name), users.id
             LIMIT 1)
         RETURNING user_id",
        team_id
    )
    .fetch_optional(conn)
    .await
}
