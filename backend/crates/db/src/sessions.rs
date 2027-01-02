//! The `sessions` table.

use chrono::{DateTime, Utc};
use domain::sessions::{ClientInfo, DeviceSession};
use sqlx::PgConnection;
use uuid::Uuid;

/// The session behind a request.
#[derive(Debug, Clone, Copy)]
pub struct OpenSession {
    /// Session id.
    pub id: Uuid,
    /// Who is logged in.
    pub user_id: Uuid,
}

/// Stores a new session. `used_two_factor` says whether a code was given.
pub async fn insert(
    conn: &mut PgConnection,
    user_id: Uuid,
    token_hash: &[u8],
    client: &ClientInfo,
    expires_at: DateTime<Utc>,
    used_two_factor: bool,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO sessions (id, user_id, token_hash, ip, user_agent, expires_at, used_two_factor)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
        Uuid::now_v7(),
        user_id,
        token_hash,
        client.ip,
        client.user_agent,
        expires_at,
        used_two_factor,
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Finds a session that has not ended, for a user who is still active.
pub async fn find_open(
    conn: &mut PgConnection,
    token_hash: &[u8],
    idle_cutoff: DateTime<Utc>,
) -> sqlx::Result<Option<OpenSession>> {
    sqlx::query_as!(
        OpenSession,
        "SELECT sessions.id, sessions.user_id
         FROM sessions
         JOIN users ON users.id = sessions.user_id
         WHERE sessions.token_hash = $1
           AND sessions.revoked_at IS NULL
           AND sessions.expires_at > now()
           AND sessions.last_seen_at > $2
           AND users.is_active",
        token_hash,
        idle_cutoff
    )
    .fetch_optional(conn)
    .await
}

/// Renews a session by noting that it was used.
///
/// Writes at most once a minute per session, so screens that refresh often do
/// not turn every read into a write.
pub async fn touch(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE sessions SET last_seen_at = now()
         WHERE id = $1 AND last_seen_at < now() - interval '1 minute'",
        id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Lists open sessions of all users, most recently used first.
pub async fn list_open(
    conn: &mut PgConnection,
    idle_cutoff: DateTime<Utc>,
    search: Option<&str>,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<DeviceSession>> {
    sqlx::query_as!(
        DeviceSession,
        r#"SELECT sessions.id, sessions.user_id, users.full_name AS user_name,
                  users.email AS user_email, sessions.ip, sessions.user_agent,
                  sessions.used_two_factor, sessions.created_at, sessions.last_seen_at,
                  ARRAY(SELECT roles.name FROM user_access_roles AS held
                        JOIN roles ON roles.id = held.role_id
                        WHERE held.user_id = users.id
                        ORDER BY roles.name) AS "role_names!"
           FROM sessions
           JOIN users ON users.id = sessions.user_id
           WHERE sessions.revoked_at IS NULL
             AND sessions.expires_at > now()
             AND sessions.last_seen_at > $1
             AND users.is_active
             AND ($2::text IS NULL
                  OR strpos(lower(users.full_name), lower($2)) > 0
                  OR strpos(users.email, lower($2)) > 0
                  OR strpos(sessions.ip, $2) > 0)
           ORDER BY sessions.last_seen_at DESC, sessions.id
           LIMIT $3 OFFSET $4"#,
        idle_cutoff,
        search,
        limit,
        offset
    )
    .fetch_all(conn)
    .await
}

/// Counts what [`list_open`] would return without paging.
pub async fn count_open(
    conn: &mut PgConnection,
    idle_cutoff: DateTime<Utc>,
    search: Option<&str>,
) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!"
           FROM sessions
           JOIN users ON users.id = sessions.user_id
           WHERE sessions.revoked_at IS NULL
             AND sessions.expires_at > now()
             AND sessions.last_seen_at > $1
             AND users.is_active
             AND ($2::text IS NULL
                  OR strpos(lower(users.full_name), lower($2)) > 0
                  OR strpos(users.email, lower($2)) > 0
                  OR strpos(sessions.ip, $2) > 0)"#,
        idle_cutoff,
        search
    )
    .fetch_one(conn)
    .await
}

/// Finds whose session this is, if it has not been ended already.
pub async fn find_owner(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "SELECT user_id FROM sessions WHERE id = $1 AND revoked_at IS NULL",
        id
    )
    .fetch_optional(conn)
    .await
}

/// Ends one session.
pub async fn revoke(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE sessions SET revoked_at = now() WHERE id = $1 AND revoked_at IS NULL",
        id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Ends all of a user's sessions, except `keep` if given.
pub async fn revoke_for_user(
    conn: &mut PgConnection,
    user_id: Uuid,
    keep: Option<Uuid>,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE sessions SET revoked_at = now()
         WHERE user_id = $1 AND revoked_at IS NULL AND ($2::uuid IS NULL OR id <> $2)",
        user_id,
        keep
    )
    .execute(conn)
    .await?;
    Ok(())
}
