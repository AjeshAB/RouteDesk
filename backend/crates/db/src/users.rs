//! The `users` table, and the roles, teams and projects of each user.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use domain::{
    shared::PageRequest,
    teams::TeamPlace,
    users::{RoleSummary, User, UserFilter, UserInput, UserProject, UserTeam},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// What a login needs to know about a user.
#[derive(Debug)]
pub struct Credentials {
    /// User id.
    pub id: Uuid,
    /// Login name.
    pub email: String,
    /// Stored password hash.
    pub password_hash: String,
    /// Whether the person can log in.
    pub is_active: bool,
}

/// A `users` row, before its roles, teams and projects are added.
struct UserRow {
    id: Uuid,
    email: String,
    full_name: String,
    is_active: bool,
    must_change_password: bool,
    last_login_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    two_factor_enabled: bool,
    two_factor_required: bool,
}

/// Loads the password hash for a login name.
pub async fn find_credentials_by_email(
    conn: &mut PgConnection,
    email: &str,
) -> sqlx::Result<Option<Credentials>> {
    sqlx::query_as!(
        Credentials,
        "SELECT id, email, password_hash, is_active FROM users WHERE email = $1",
        email
    )
    .fetch_optional(conn)
    .await
}

/// Loads the password hash for a user, and holds the row until the transaction
/// ends.
pub async fn lock_credentials(
    conn: &mut PgConnection,
    id: Uuid,
) -> sqlx::Result<Option<Credentials>> {
    sqlx::query_as!(
        Credentials,
        "SELECT id, email, password_hash, is_active FROM users WHERE id = $1 FOR UPDATE",
        id
    )
    .fetch_optional(conn)
    .await
}

/// Loads one user with their roles, teams and projects.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<User>> {
    let row = sqlx::query_as!(
        UserRow,
        r#"SELECT id, email, full_name, is_active, must_change_password, last_login_at, created_at,
                  EXISTS (SELECT 1 FROM user_two_factor
                          WHERE user_id = users.id AND enabled_at IS NOT NULL)
                      AS "two_factor_enabled!",
                  EXISTS (SELECT 1 FROM user_access_roles AS held
                          JOIN roles ON roles.id = held.role_id
                          WHERE held.user_id = users.id AND roles.requires_two_factor)
                      AS "two_factor_required!"
           FROM users WHERE id = $1"#,
        id
    )
    .fetch_optional(&mut *conn)
    .await?;
    let rows = row.into_iter().collect();
    Ok(attach_access(conn, rows).await?.pop())
}

/// Lists users by name.
pub async fn list(
    conn: &mut PgConnection,
    filter: &UserFilter,
    page: PageRequest,
) -> sqlx::Result<Vec<User>> {
    let rows = sqlx::query_as!(
        UserRow,
        r#"SELECT id, email, full_name, is_active, must_change_password, last_login_at, created_at,
                  EXISTS (SELECT 1 FROM user_two_factor
                          WHERE user_id = users.id AND enabled_at IS NOT NULL)
                      AS "two_factor_enabled!",
                  EXISTS (SELECT 1 FROM user_access_roles AS held
                          JOIN roles ON roles.id = held.role_id
                          WHERE held.user_id = users.id AND roles.requires_two_factor)
                      AS "two_factor_required!"
           FROM users
         WHERE ($1::text IS NULL
                OR strpos(lower(full_name), lower($1)) > 0
                OR strpos(email, lower($1)) > 0)
           AND ($2::boolean IS NULL OR is_active = $2)
           AND ($3::uuid IS NULL OR EXISTS (
                SELECT 1 FROM user_access_roles WHERE user_id = users.id AND role_id = $3))
           AND ($4::uuid IS NULL OR EXISTS (
                SELECT 1 FROM team_members WHERE user_id = users.id AND team_id = $4))
         ORDER BY lower(full_name), id
         LIMIT $5 OFFSET $6"#,
        filter.search,
        filter.is_active,
        filter.role_id,
        filter.team_id,
        page.limit(),
        page.offset()
    )
    .fetch_all(&mut *conn)
    .await?;
    attach_access(conn, rows).await
}

/// Counts what [`list`] would return without paging.
pub async fn count(conn: &mut PgConnection, filter: &UserFilter) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!"
           FROM users
           WHERE ($1::text IS NULL
                  OR strpos(lower(full_name), lower($1)) > 0
                  OR strpos(email, lower($1)) > 0)
             AND ($2::boolean IS NULL OR is_active = $2)
             AND ($3::uuid IS NULL OR EXISTS (
                  SELECT 1 FROM user_access_roles WHERE user_id = users.id AND role_id = $3))
             AND ($4::uuid IS NULL OR EXISTS (
                  SELECT 1 FROM team_members WHERE user_id = users.id AND team_id = $4))"#,
        filter.search,
        filter.is_active,
        filter.role_id,
        filter.team_id
    )
    .fetch_one(conn)
    .await
}

/// Stores a new user, who has to replace the given password at first login.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    input: &UserInput,
    password_hash: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO users (id, email, full_name, password_hash, is_active)
         VALUES ($1, $2, $3, $4, $5)",
        id,
        input.email,
        input.full_name,
        password_hash,
        input.is_active
    )
    .execute(&mut *conn)
    .await?;
    replace_roles(conn, id, &input.role_ids).await?;
    replace_teams(conn, id, &input.teams).await?;
    replace_projects(conn, id, &input.project_ids).await
}

/// Stores changed details, roles, teams and projects.
pub async fn update(conn: &mut PgConnection, id: Uuid, input: &UserInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE users SET email = $2, full_name = $3, is_active = $4, updated_at = now()
         WHERE id = $1",
        id,
        input.email,
        input.full_name,
        input.is_active
    )
    .execute(&mut *conn)
    .await?;
    replace_roles(conn, id, &input.role_ids).await?;
    replace_teams(conn, id, &input.teams).await?;
    replace_projects(conn, id, &input.project_ids).await
}

/// Stores a new password hash.
pub async fn set_password(
    conn: &mut PgConnection,
    id: Uuid,
    password_hash: &str,
    must_change_password: bool,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE users SET password_hash = $2, must_change_password = $3, updated_at = now()
         WHERE id = $1",
        id,
        password_hash,
        must_change_password
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Notes a successful login.
pub async fn record_login(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("UPDATE users SET last_login_at = now() WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Counts active users who hold the protected Admin role, which no team gives.
pub async fn count_active_admins(conn: &mut PgConnection) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        r#"SELECT count(DISTINCT users.id) AS "count!"
           FROM users
           JOIN user_roles ON user_roles.user_id = users.id
           JOIN roles ON roles.id = user_roles.role_id
           WHERE users.is_active AND roles.is_protected"#
    )
    .fetch_one(conn)
    .await
}

/// Replaces the roles a user holds directly.
async fn replace_roles(
    conn: &mut PgConnection,
    user_id: Uuid,
    role_ids: &[Uuid],
) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM user_roles WHERE user_id = $1", user_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query!(
        "INSERT INTO user_roles (user_id, role_id) SELECT $1, unnest($2::uuid[])",
        user_id,
        role_ids
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Replaces the teams a user is in.
async fn replace_teams(
    conn: &mut PgConnection,
    user_id: Uuid,
    teams: &[TeamPlace],
) -> sqlx::Result<()> {
    let (team_ids, positions): (Vec<Uuid>, Vec<String>) = teams
        .iter()
        .map(|place| (place.team_id, place.position.as_str().to_owned()))
        .unzip();
    sqlx::query!("DELETE FROM team_members WHERE user_id = $1", user_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query!(
        "INSERT INTO team_members (team_id, user_id, position)
         SELECT chosen.team_id, $1, chosen.position
         FROM unnest($2::uuid[], $3::text[]) AS chosen (team_id, position)",
        user_id,
        &team_ids,
        &positions
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Replaces the projects a customer login can see.
async fn replace_projects(
    conn: &mut PgConnection,
    user_id: Uuid,
    project_ids: &[Uuid],
) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM user_projects WHERE user_id = $1", user_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query!(
        "INSERT INTO user_projects (user_id, project_id) SELECT $1, unnest($2::uuid[])",
        user_id,
        project_ids
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Loads the projects of several users, by name.
async fn projects_by_user(
    conn: &mut PgConnection,
    user_ids: &[Uuid],
) -> sqlx::Result<HashMap<Uuid, Vec<UserProject>>> {
    let rows = sqlx::query!(
        "SELECT user_projects.user_id, projects.id, projects.name
         FROM user_projects
         JOIN projects ON projects.id = user_projects.project_id
         WHERE user_projects.user_id = ANY($1)
         ORDER BY lower(projects.name)",
        user_ids
    )
    .fetch_all(conn)
    .await?;
    let mut projects: HashMap<Uuid, Vec<UserProject>> = HashMap::new();
    for row in rows {
        projects.entry(row.user_id).or_default().push(UserProject {
            id: row.id,
            name: row.name,
        });
    }
    Ok(projects)
}

/// Loads the teams of several users, by name.
async fn teams_by_user(
    conn: &mut PgConnection,
    user_ids: &[Uuid],
) -> sqlx::Result<HashMap<Uuid, Vec<UserTeam>>> {
    let rows = sqlx::query!(
        "SELECT team_members.user_id, team_members.position, teams.id, teams.name
         FROM team_members
         JOIN teams ON teams.id = team_members.team_id
         WHERE team_members.user_id = ANY($1)
         ORDER BY lower(teams.name)",
        user_ids
    )
    .fetch_all(conn)
    .await?;
    let mut teams: HashMap<Uuid, Vec<UserTeam>> = HashMap::new();
    for row in rows {
        teams.entry(row.user_id).or_default().push(UserTeam {
            id: row.id,
            name: row.name,
            position: parse_stored(&row.position)?,
        });
    }
    Ok(teams)
}

/// Adds roles, teams and projects to loaded rows, with one query each however many rows
/// there are.
async fn attach_access(conn: &mut PgConnection, rows: Vec<UserRow>) -> sqlx::Result<Vec<User>> {
    let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
    let role_rows = sqlx::query!(
        "SELECT user_roles.user_id, roles.id, roles.name, roles.portal, roles.is_protected
         FROM user_roles
         JOIN roles ON roles.id = user_roles.role_id
         WHERE user_roles.user_id = ANY($1)
         ORDER BY lower(roles.name)",
        &ids
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut teams = teams_by_user(&mut *conn, &ids).await?;
    let mut projects = projects_by_user(conn, &ids).await?;

    let mut roles_by_user: HashMap<Uuid, Vec<RoleSummary>> = HashMap::new();
    for row in role_rows {
        roles_by_user
            .entry(row.user_id)
            .or_default()
            .push(RoleSummary {
                id: row.id,
                name: row.name,
                portal: parse_stored(&row.portal)?,
                is_protected: row.is_protected,
            });
    }

    Ok(rows
        .into_iter()
        .map(|row| User {
            roles: roles_by_user.remove(&row.id).unwrap_or_default(),
            teams: teams.remove(&row.id).unwrap_or_default(),
            projects: projects.remove(&row.id).unwrap_or_default(),
            id: row.id,
            email: row.email,
            full_name: row.full_name,
            is_active: row.is_active,
            must_change_password: row.must_change_password,
            two_factor_enabled: row.two_factor_enabled,
            two_factor_required: row.two_factor_required,
            last_login_at: row.last_login_at,
            created_at: row.created_at,
        })
        .collect())
}
