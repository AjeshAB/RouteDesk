//! The `list_options` table: choices that an administrator can extend.

use domain::lists::{ListKey, ListOption, ListOptionInput};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// A `list_options` row.
struct OptionRow {
    id: Uuid,
    list: String,
    label: String,
    position: i32,
    is_active: bool,
    is_single: bool,
    meaning: Option<String>,
}

impl TryFrom<OptionRow> for ListOption {
    type Error = sqlx::Error;

    fn try_from(row: OptionRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            list: parse_stored(&row.list)?,
            label: row.label,
            position: row.position,
            is_active: row.is_active,
            is_single: row.is_single,
            meaning: row.meaning.as_deref().map(parse_stored).transpose()?,
        })
    }
}

/// Lists every choice of every list, in order.
pub async fn list(conn: &mut PgConnection) -> sqlx::Result<Vec<ListOption>> {
    sqlx::query_as!(
        OptionRow,
        "SELECT id, list, label, position, is_active, is_single, meaning FROM list_options
         ORDER BY list, position, lower(label)"
    )
    .fetch_all(conn)
    .await?
    .into_iter()
    .map(ListOption::try_from)
    .collect()
}

/// Loads one choice.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<ListOption>> {
    sqlx::query_as!(
        OptionRow,
        "SELECT id, list, label, position, is_active, is_single, meaning
         FROM list_options WHERE id = $1",
        id
    )
    .fetch_optional(conn)
    .await?
    .map(ListOption::try_from)
    .transpose()
}

/// Stores a new choice.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    list: ListKey,
    input: &ListOptionInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO list_options (id, list, label, position, is_active, is_single)
         VALUES ($1, $2, $3, $4, $5, $6)",
        id,
        list.as_str(),
        input.label,
        input.position,
        input.is_active,
        input.is_single
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed choice.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    input: &ListOptionInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE list_options SET label = $2, position = $3, is_active = $4, is_single = $5
         WHERE id = $1",
        id,
        input.label,
        input.position,
        input.is_active,
        input.is_single
    )
    .execute(conn)
    .await?;
    Ok(())
}
