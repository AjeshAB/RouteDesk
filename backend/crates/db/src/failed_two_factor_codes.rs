//! The `failed_two_factor_codes` table.

use domain::two_factor::CodeAttempts;
use sqlx::PgConnection;
use uuid::Uuid;

/// Counts a person's recent wrong codes.
pub async fn count_recent(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<CodeAttempts> {
    sqlx::query_as!(
        CodeAttempts,
        r#"SELECT count(*) AS "recent!"
           FROM failed_two_factor_codes
           WHERE user_id = $1
             AND attempted_at > now() - make_interval(mins => $2)"#,
        user_id,
        i32::try_from(CodeAttempts::WINDOW_MINUTES).unwrap_or(i32::MAX),
    )
    .fetch_one(conn)
    .await
}

/// Records a wrong code, and drops records too old to matter.
pub async fn insert(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM failed_two_factor_codes WHERE attempted_at < now() - interval '1 day'"
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query!(
        "INSERT INTO failed_two_factor_codes (user_id) VALUES ($1)",
        user_id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Forgets a person's wrong codes, after a right one.
pub async fn clear(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM failed_two_factor_codes WHERE user_id = $1",
        user_id
    )
    .execute(conn)
    .await?;
    Ok(())
}
