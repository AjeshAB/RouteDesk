//! The `login_challenges` table: correct passwords that wait for their code.

use chrono::{DateTime, Utc};
use domain::sessions::ClientInfo;
use sqlx::PgConnection;
use uuid::Uuid;

/// A login waiting for its code.
#[derive(Debug)]
pub struct OpenChallenge {
    /// Challenge id.
    pub id: Uuid,
    /// Whose password it was.
    pub user_id: Uuid,
}

/// Stores a new challenge, and drops the person's older ones and everybody's
/// expired ones.
pub async fn insert(
    conn: &mut PgConnection,
    user_id: Uuid,
    token_hash: &[u8],
    client: &ClientInfo,
    expires_at: DateTime<Utc>,
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM login_challenges WHERE user_id = $1 OR expires_at < now()",
        user_id
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query!(
        "INSERT INTO login_challenges (id, user_id, token_hash, ip, user_agent, expires_at)
         VALUES ($1, $2, $3, $4, $5, $6)",
        Uuid::now_v7(),
        user_id,
        token_hash,
        client.ip,
        client.user_agent,
        expires_at
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Finds a challenge that has not expired, for a user who is still active.
pub async fn find_open(
    conn: &mut PgConnection,
    token_hash: &[u8],
) -> sqlx::Result<Option<OpenChallenge>> {
    sqlx::query_as!(
        OpenChallenge,
        "SELECT login_challenges.id, login_challenges.user_id
         FROM login_challenges
         JOIN users ON users.id = login_challenges.user_id
         WHERE login_challenges.token_hash = $1
           AND login_challenges.expires_at > now()
           AND users.is_active",
        token_hash
    )
    .fetch_optional(conn)
    .await
}

/// Removes a challenge once its code was given.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM login_challenges WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Removes all of a person's challenges, such as when the password changes.
pub async fn delete_for_user(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM login_challenges WHERE user_id = $1", user_id)
        .execute(conn)
        .await?;
    Ok(())
}
