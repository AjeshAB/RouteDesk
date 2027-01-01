//! The `teams` table and the members of each team.

use domain::teams::{StaffAbsence, Team, TeamInput, TeamMember, TeamPosition, TeamSharing};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// Lists teams by name, those in use first. With `ids`, only those teams.
async fn select(conn: &mut PgConnection, ids: Option<&[Uuid]>) -> sqlx::Result<Vec<Team>> {
    let rows = sqlx::query!(
        r#"SELECT teams.id, teams.name, teams.description,
                  teams.lead_role_id, lead_roles.name AS "lead_role_name?",
                  teams.employee_role_id, employee_roles.name AS "employee_role_name?",
                  teams.is_active, teams.sharing, teams.shares_with_leads, teams.skips_away,
                  (SELECT count(*) FROM team_members
                   WHERE team_id = teams.id) AS "member_count!"
           FROM teams
           LEFT JOIN roles AS lead_roles ON lead_roles.id = teams.lead_role_id
           LEFT JOIN roles AS employee_roles ON employee_roles.id = teams.employee_role_id
           WHERE $1::uuid[] IS NULL OR teams.id = ANY($1)
           ORDER BY teams.is_active DESC, lower(teams.name)"#,
        ids
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(Team {
                id: row.id,
                name: row.name,
                description: row.description,
                lead_role_id: row.lead_role_id,
                lead_role_name: row.lead_role_name,
                employee_role_id: row.employee_role_id,
                employee_role_name: row.employee_role_name,
                is_active: row.is_active,
                sharing: TeamSharing {
                    sharing: parse_stored(&row.sharing)?,
                    shares_with_leads: row.shares_with_leads,
                    skips_away: row.skips_away,
                },
                member_count: row.member_count,
            })
        })
        .collect()
}

/// Lists every team.
pub async fn list(conn: &mut PgConnection) -> sqlx::Result<Vec<Team>> {
    select(conn, None).await
}

/// Loads the given teams. Ids that do not exist are left out.
pub async fn find_many(conn: &mut PgConnection, ids: &[Uuid]) -> sqlx::Result<Vec<Team>> {
    select(conn, Some(ids)).await
}

/// Loads one team.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Team>> {
    Ok(select(conn, Some(&[id])).await?.pop())
}

/// Stores a new team.
pub async fn insert(conn: &mut PgConnection, id: Uuid, input: &TeamInput) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO teams (id, name, description, lead_role_id, employee_role_id, is_active,
                            sharing, shares_with_leads, skips_away)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        id,
        input.name,
        input.description,
        input.lead_role_id,
        input.employee_role_id,
        input.is_active,
        input.sharing.sharing.as_str(),
        input.sharing.shares_with_leads,
        input.sharing.skips_away
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed team.
pub async fn update(conn: &mut PgConnection, id: Uuid, input: &TeamInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE teams
         SET name = $2, description = $3, lead_role_id = $4, employee_role_id = $5,
             is_active = $6, sharing = $7, shares_with_leads = $8, skips_away = $9,
             updated_at = now()
         WHERE id = $1",
        id,
        input.name,
        input.description,
        input.lead_role_id,
        input.employee_role_id,
        input.is_active,
        input.sharing.sharing.as_str(),
        input.sharing.shares_with_leads,
        input.sharing.skips_away
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Lists the ids of the teams that a person is in.
pub async fn ids_of_user(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        "SELECT team_id FROM team_members WHERE user_id = $1",
        user_id
    )
    .fetch_all(conn)
    .await
}

/// Lists the people in a team, leads first.
pub async fn list_members(conn: &mut PgConnection, team_id: Uuid) -> sqlx::Result<Vec<TeamMember>> {
    let rows = sqlx::query!(
        r#"SELECT users.id, users.full_name, users.email, users.is_active, team_members.position,
                staff_absences.user_id IS NOT NULL AS "is_away!", staff_absences.back_at
         FROM team_members
         JOIN users ON users.id = team_members.user_id
         LEFT JOIN staff_absences ON staff_absences.user_id = users.id
              AND (staff_absences.back_at IS NULL OR staff_absences.back_at > now())
         WHERE team_members.team_id = $1
         ORDER BY team_members.position = 'lead' DESC, lower(users.full_name), users.id"#,
        team_id
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(TeamMember {
                user_id: row.id,
                full_name: row.full_name,
                email: row.email,
                is_active: row.is_active,
                position: parse_stored(&row.position)?,
                absence: StaffAbsence {
                    is_away: row.is_away,
                    back_at: row.back_at,
                },
            })
        })
        .collect()
}

/// Names the people in a team who have no role at all, and so could not open any
/// page.
pub async fn members_without_role(
    conn: &mut PgConnection,
    team_id: Uuid,
) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar!(
        "SELECT users.full_name
         FROM team_members
         JOIN users ON users.id = team_members.user_id
         WHERE team_members.team_id = $1
           AND NOT EXISTS (SELECT 1 FROM user_access_roles WHERE user_id = users.id)
         ORDER BY lower(users.full_name)",
        team_id
    )
    .fetch_all(conn)
    .await
}

/// Puts a person in a team, or changes what they are there.
pub async fn set_member(
    conn: &mut PgConnection,
    team_id: Uuid,
    user_id: Uuid,
    position: TeamPosition,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO team_members (team_id, user_id, position) VALUES ($1, $2, $3)
         ON CONFLICT (team_id, user_id) DO UPDATE SET position = EXCLUDED.position",
        team_id,
        user_id,
        position.as_str()
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Takes a person out of a team.
pub async fn remove_member(
    conn: &mut PgConnection,
    team_id: Uuid,
    user_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM team_members WHERE team_id = $1 AND user_id = $2",
        team_id,
        user_id
    )
    .execute(conn)
    .await?;
    Ok(())
}
