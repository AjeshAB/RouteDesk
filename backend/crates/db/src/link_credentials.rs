//! The `link_credentials` and `link_credential_passwords` tables.
//!
//! Passwords arrive here encrypted. Only [`find_ciphertext`] returns one.

use chrono::{DateTime, Utc};
use domain::links::{Credential, CredentialInput};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// A `link_credentials` row with facts about its current password.
struct CredentialRow {
    id: Uuid,
    link_id: Uuid,
    kind: String,
    name: String,
    address: Option<String>,
    username: Option<String>,
    notes: Option<String>,
    has_password: bool,
    password_changed_at: Option<DateTime<Utc>>,
}

/// Lists the logins of a link, in the order they were added.
pub async fn list(conn: &mut PgConnection, link_id: Uuid) -> sqlx::Result<Vec<Credential>> {
    select(conn, None, Some(link_id)).await
}

/// Loads one login.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Credential>> {
    Ok(select(conn, Some(id), None).await?.pop())
}

/// Loads one login or those of one link.
async fn select(
    conn: &mut PgConnection,
    id: Option<Uuid>,
    link_id: Option<Uuid>,
) -> sqlx::Result<Vec<Credential>> {
    sqlx::query_as!(
        CredentialRow,
        r#"SELECT link_credentials.id, link_id, kind, name, address, username, notes,
                  coalesce(latest.ciphertext IS NOT NULL, FALSE) AS "has_password!",
                  latest.created_at AS "password_changed_at?"
           FROM link_credentials
           LEFT JOIN LATERAL (
               SELECT ciphertext, created_at FROM link_credential_passwords
               WHERE credential_id = link_credentials.id
               ORDER BY id DESC LIMIT 1) AS latest ON TRUE
           WHERE ($1::uuid IS NULL OR link_credentials.id = $1)
             AND ($2::uuid IS NULL OR link_id = $2)
           ORDER BY link_credentials.created_at, link_credentials.id"#,
        id,
        link_id
    )
    .fetch_all(conn)
    .await?
    .into_iter()
    .map(|row| {
        Ok(Credential {
            id: row.id,
            link_id: row.link_id,
            kind: parse_stored(&row.kind)?,
            name: row.name,
            address: row.address,
            username: row.username,
            notes: row.notes,
            has_password: row.has_password,
            password_changed_at: row.password_changed_at,
        })
    })
    .collect()
}

/// Loads the encrypted current password, if there is one.
pub async fn find_ciphertext(
    conn: &mut PgConnection,
    credential_id: Uuid,
) -> sqlx::Result<Option<Vec<u8>>> {
    let latest = sqlx::query_scalar!(
        "SELECT ciphertext FROM link_credential_passwords
         WHERE credential_id = $1 ORDER BY id DESC LIMIT 1",
        credential_id
    )
    .fetch_optional(conn)
    .await?;
    Ok(latest.flatten())
}

/// Stores a new login, without its password.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    link_id: Uuid,
    input: &CredentialInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO link_credentials (id, link_id, kind, name, address, username, notes)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
        id,
        link_id,
        input.kind.as_str(),
        input.name,
        input.address,
        input.username,
        input.notes
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed login, without its password.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    input: &CredentialInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE link_credentials
         SET kind = $2, name = $3, address = $4, username = $5, notes = $6
         WHERE id = $1",
        id,
        input.kind.as_str(),
        input.name,
        input.address,
        input.username,
        input.notes
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Makes an encrypted password the current one. Pass `None` to have no password.
/// Earlier ones stay stored.
pub async fn add_password(
    conn: &mut PgConnection,
    credential_id: Uuid,
    ciphertext: Option<&[u8]>,
    key_id: &str,
    actor_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO link_credential_passwords (credential_id, ciphertext, key_id, actor_id)
         VALUES ($1, $2, $3, $4)",
        credential_id,
        ciphertext,
        key_id,
        actor_id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes a login with all its passwords.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM link_credentials WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}
