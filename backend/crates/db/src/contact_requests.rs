//! The `contact_requests` table.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

/// Makes messages from the contact form wait for each other until the
/// transaction ends, so that many sent at once cannot pass the limits together.
pub async fn lock(conn: &mut PgConnection) -> sqlx::Result<()> {
    sqlx::query!("SELECT pg_advisory_xact_lock(hashtextextended('contact_requests', 0))")
        .fetch_one(conn)
        .await?;
    Ok(())
}

/// Counts the messages sent since a moment, by one address or by everyone.
pub async fn count_since(
    conn: &mut PgConnection,
    email: Option<&str>,
    since: DateTime<Utc>,
) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM contact_requests
           WHERE created_at > $1 AND ($2::TEXT IS NULL OR email = $2)"#,
        since,
        email,
    )
    .fetch_one(conn)
    .await
}

/// Remembers that an address wrote, and the ticket it became.
pub async fn insert(conn: &mut PgConnection, email: &str, ticket_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO contact_requests (id, email, ticket_id) VALUES ($1, $2, $3)",
        Uuid::now_v7(),
        email,
        ticket_id,
    )
    .execute(conn)
    .await?;
    Ok(())
}
