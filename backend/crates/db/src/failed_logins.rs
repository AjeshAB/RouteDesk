//! The `failed_logins` table.

use domain::sessions::LoginAttempts;
use sqlx::PgConnection;

/// Counts recent failures for an email, an IP address, and the two together.
pub async fn count_recent(
    conn: &mut PgConnection,
    email: &str,
    ip: &str,
) -> sqlx::Result<LoginAttempts> {
    sqlx::query_as!(
        LoginAttempts,
        r#"SELECT count(*) FILTER (WHERE email = $1 AND ip = $2) AS "for_email_and_ip!",
                  count(*) FILTER (WHERE email = $1) AS "for_email!",
                  count(*) FILTER (WHERE ip = $2) AS "for_ip!"
           FROM failed_logins
           WHERE (email = $1 OR ip = $2)
             AND attempted_at > now() - make_interval(mins => $3)"#,
        email,
        ip,
        i32::try_from(LoginAttempts::WINDOW_MINUTES).unwrap_or(i32::MAX),
    )
    .fetch_one(conn)
    .await
}

/// Records a failure, and drops records too old to matter.
pub async fn insert(conn: &mut PgConnection, email: &str, ip: &str) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM failed_logins WHERE attempted_at < now() - interval '1 day'")
        .execute(&mut *conn)
        .await?;
    sqlx::query!(
        "INSERT INTO failed_logins (email, ip) VALUES ($1, $2)",
        email,
        ip
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Forgets failures for an email from one IP address, after a successful login.
pub async fn clear(conn: &mut PgConnection, email: &str, ip: &str) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM failed_logins WHERE email = $1 AND ip = $2",
        email,
        ip
    )
    .execute(conn)
    .await?;
    Ok(())
}
