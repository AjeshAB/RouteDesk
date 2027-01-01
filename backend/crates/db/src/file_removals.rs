//! The `file_removals` table: content that has to go from the file storage.

use sqlx::PgConnection;
use uuid::Uuid;

/// Notes that content has to go unless [`cancel`] is called within an hour. Call
/// it before the content is stored, so that a failed upload leaves nothing
/// behind.
pub async fn plan(conn: &mut PgConnection, file_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO file_removals (file_id, remove_after) VALUES ($1, now() + interval '1 hour')",
        file_id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Keeps content, because its record is stored now. Returns whether it was still
/// there to keep.
pub async fn cancel(conn: &mut PgConnection, file_id: Uuid) -> sqlx::Result<bool> {
    let done = sqlx::query!("DELETE FROM file_removals WHERE file_id = $1", file_id)
        .execute(conn)
        .await?;
    Ok(done.rows_affected() > 0)
}

/// Picks content that is due and holds it until the transaction ends. Leaves out
/// what another copy of the program is working on.
pub async fn lock_due(conn: &mut PgConnection, limit: i64) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        "SELECT file_id FROM file_removals WHERE remove_after <= now()
         ORDER BY remove_after LIMIT $1 FOR UPDATE SKIP LOCKED",
        limit
    )
    .fetch_all(conn)
    .await
}

/// Forgets content that is gone from the storage.
pub async fn finish(conn: &mut PgConnection, file_ids: &[Uuid]) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM file_removals WHERE file_id = ANY($1)",
        file_ids
    )
    .execute(conn)
    .await?;
    Ok(())
}
