//! The `field_settings` table: built-in fields that are hidden or required.

use domain::fields::{FieldRule, FieldSetting, RecordKind};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// Lists what was set for the built-in fields of one kind of record.
pub async fn list(conn: &mut PgConnection, record: RecordKind) -> sqlx::Result<Vec<FieldSetting>> {
    sqlx::query!(
        "SELECT key, is_shown, required_from FROM field_settings WHERE record = $1",
        record.as_str()
    )
    .fetch_all(conn)
    .await?
    .into_iter()
    .map(|row| {
        Ok(FieldSetting {
            key: row.key,
            rule: FieldRule {
                is_shown: row.is_shown,
                required_from: row.required_from.as_deref().map(parse_stored).transpose()?,
            },
        })
    })
    .collect()
}

/// Stores the rule of a built-in field and returns the id of its line.
pub async fn set(
    conn: &mut PgConnection,
    record: RecordKind,
    key: &str,
    rule: FieldRule,
) -> sqlx::Result<Uuid> {
    sqlx::query_scalar!(
        "INSERT INTO field_settings (id, record, key, is_shown, required_from)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (record, key) DO UPDATE
         SET is_shown = EXCLUDED.is_shown, required_from = EXCLUDED.required_from
         RETURNING id",
        Uuid::now_v7(),
        record.as_str(),
        key,
        rule.is_shown,
        rule.required_from.map(|from| from.as_str())
    )
    .fetch_one(conn)
    .await
}
