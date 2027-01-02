//! The `user_two_factor` and `two_factor_backup_codes` tables: each person's
//! authenticator secret and backup codes.

use sqlx::PgConnection;
use uuid::Uuid;

/// A person's stored secret, still encrypted.
#[derive(Debug)]
pub struct StoredSecret {
    /// The secret, encrypted for this user.
    pub ciphertext: Vec<u8>,
    /// Which key encrypted it.
    pub key_id: String,
    /// Whether setting it up was finished.
    pub is_enabled: bool,
}

/// Loads a person's secret and holds the row until the transaction ends, so two
/// requests cannot both accept the same code.
pub async fn lock(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<Option<StoredSecret>> {
    sqlx::query_as!(
        StoredSecret,
        r#"SELECT ciphertext, key_id, enabled_at IS NOT NULL AS "is_enabled!"
           FROM user_two_factor WHERE user_id = $1 FOR UPDATE"#,
        user_id
    )
    .fetch_optional(conn)
    .await
}

/// Whether a person has finished setting it up.
pub async fn is_enabled(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM user_two_factor
                          WHERE user_id = $1 AND enabled_at IS NOT NULL) AS "is_enabled!""#,
        user_id
    )
    .fetch_one(conn)
    .await
}

/// Stores a new secret that still has to be confirmed with a code. Replaces a
/// secret whose setup was not finished.
pub async fn start_setup(
    conn: &mut PgConnection,
    user_id: Uuid,
    ciphertext: &[u8],
    key_id: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO user_two_factor (user_id, ciphertext, key_id) VALUES ($1, $2, $3)
         ON CONFLICT (user_id) DO UPDATE
         SET ciphertext = EXCLUDED.ciphertext, key_id = EXCLUDED.key_id,
             enabled_at = NULL, last_used_step = NULL, created_at = now()
         WHERE user_two_factor.enabled_at IS NULL",
        user_id,
        ciphertext,
        key_id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Finishes the setup.
pub async fn enable(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE user_two_factor SET enabled_at = now() WHERE user_id = $1",
        user_id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Notes the step of an accepted code. Returns false if that step or a later
/// one was used already, so the code must be refused.
pub async fn use_step(conn: &mut PgConnection, user_id: Uuid, step: i64) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE user_two_factor SET last_used_step = $2
         WHERE user_id = $1 AND (last_used_step IS NULL OR last_used_step < $2)",
        user_id,
        step
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Removes the secret and the backup codes. Returns false if there was nothing.
pub async fn delete(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<bool> {
    sqlx::query!(
        "DELETE FROM two_factor_backup_codes WHERE user_id = $1",
        user_id
    )
    .execute(&mut *conn)
    .await?;
    let result = sqlx::query!("DELETE FROM user_two_factor WHERE user_id = $1", user_id)
        .execute(conn)
        .await?;
    Ok(result.rows_affected() == 1)
}

/// Replaces all of a person's backup codes with new ones, given as hashes.
pub async fn replace_backup_codes(
    conn: &mut PgConnection,
    user_id: Uuid,
    code_hashes: &[Vec<u8>],
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM two_factor_backup_codes WHERE user_id = $1",
        user_id
    )
    .execute(&mut *conn)
    .await?;
    let ids: Vec<Uuid> = code_hashes.iter().map(|_| Uuid::now_v7()).collect();
    sqlx::query!(
        "INSERT INTO two_factor_backup_codes (id, user_id, code_hash)
         SELECT new.id, $1, new.code_hash FROM unnest($2::uuid[], $3::bytea[]) AS new (id, code_hash)",
        user_id,
        &ids,
        code_hashes
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Uses up a backup code. Returns false if it is not one of the person's
/// unused codes.
pub async fn use_backup_code(
    conn: &mut PgConnection,
    user_id: Uuid,
    code_hash: &[u8],
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE two_factor_backup_codes SET used_at = now()
         WHERE user_id = $1 AND code_hash = $2 AND used_at IS NULL",
        user_id,
        code_hash
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Counts a person's unused backup codes.
pub async fn count_backup_codes_left(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM two_factor_backup_codes
           WHERE user_id = $1 AND used_at IS NULL"#,
        user_id
    )
    .fetch_one(conn)
    .await
}
