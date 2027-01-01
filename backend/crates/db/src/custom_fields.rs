//! The `custom_fields` table: fields that an administrator added to records.

use domain::fields::{CustomField, CustomFieldInput, FieldRule, RecordKind};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// A `custom_fields` row.
struct FieldRow {
    id: Uuid,
    record: String,
    group_key: String,
    label: String,
    field_type: String,
    unit: String,
    options: Vec<String>,
    is_internal: bool,
    is_shown: bool,
    required_from: Option<String>,
}

impl TryFrom<FieldRow> for CustomField {
    type Error = sqlx::Error;

    fn try_from(row: FieldRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            record: parse_stored(&row.record)?,
            field_type: parse_stored(&row.field_type)?,
            input: CustomFieldInput {
                label: row.label,
                group_key: row.group_key,
                unit: row.unit,
                options: row.options,
                is_internal: row.is_internal,
                rule: FieldRule {
                    is_shown: row.is_shown,
                    required_from: row.required_from.as_deref().map(parse_stored).transpose()?,
                },
            },
        })
    }
}

/// Lists the fields added to one kind of record, oldest first.
pub async fn list(conn: &mut PgConnection, record: RecordKind) -> sqlx::Result<Vec<CustomField>> {
    sqlx::query_as!(
        FieldRow,
        "SELECT id, record, group_key, label, field_type, unit, options, is_internal,
                is_shown, required_from
         FROM custom_fields WHERE record = $1 ORDER BY created_at, id",
        record.as_str()
    )
    .fetch_all(conn)
    .await?
    .into_iter()
    .map(CustomField::try_from)
    .collect()
}

/// Loads one field, and makes other changes to it wait.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<CustomField>> {
    sqlx::query_as!(
        FieldRow,
        "SELECT id, record, group_key, label, field_type, unit, options, is_internal,
                is_shown, required_from
         FROM custom_fields WHERE id = $1 FOR UPDATE",
        id
    )
    .fetch_optional(conn)
    .await?
    .map(CustomField::try_from)
    .transpose()
}

/// Stores a new field.
pub async fn insert(conn: &mut PgConnection, field: &CustomField) -> sqlx::Result<()> {
    let input = &field.input;
    sqlx::query!(
        "INSERT INTO custom_fields (id, record, field_type, group_key, label, unit, options,
                                    is_internal, is_shown, required_from)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        field.id,
        field.record.as_str(),
        field.field_type.as_str(),
        input.group_key,
        input.label,
        input.unit,
        &input.options,
        input.is_internal,
        input.rule.is_shown,
        input.rule.required_from.map(|from| from.as_str())
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed field.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    input: &CustomFieldInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE custom_fields
         SET group_key = $2, label = $3, unit = $4, options = $5, is_internal = $6,
             is_shown = $7, required_from = $8
         WHERE id = $1",
        id,
        input.group_key,
        input.label,
        input.unit,
        &input.options,
        input.is_internal,
        input.rule.is_shown,
        input.rule.required_from.map(|from| from.as_str())
    )
    .execute(conn)
    .await?;
    Ok(())
}
