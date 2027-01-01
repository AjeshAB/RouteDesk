//! The `noc_wall_filters` table.

use domain::noc_wall::{WallFilter, WallFilterInput, WallFilterSettings};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

/// Lists the filters that a person can use: the shared ones, then their own,
/// each by name.
pub async fn list(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<Vec<WallFilter>> {
    select(conn, user_id, None).await
}

/// Loads a filter if the person can use it.
pub async fn find(
    conn: &mut PgConnection,
    user_id: Uuid,
    id: Uuid,
) -> sqlx::Result<Option<WallFilter>> {
    Ok(select(conn, user_id, Some(id)).await?.pop())
}

/// Loads filters that a person can use.
async fn select(
    conn: &mut PgConnection,
    user_id: Uuid,
    id: Option<Uuid>,
) -> sqlx::Result<Vec<WallFilter>> {
    let rows = sqlx::query!(
        r#"SELECT noc_wall_filters.id, name, owner_id, users.full_name AS "owner_name?",
                  is_shared, settings AS "settings: Json<WallFilterSettings>"
           FROM noc_wall_filters
           LEFT JOIN users ON users.id = owner_id
           WHERE (is_shared OR owner_id = $1) AND ($2::uuid IS NULL OR noc_wall_filters.id = $2)
           ORDER BY is_shared DESC, lower(name), noc_wall_filters.id"#,
        user_id,
        id
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| WallFilter {
            id: row.id,
            name: row.name,
            owner_id: row.owner_id,
            owner_name: row.owner_name,
            is_shared: row.is_shared,
            settings: row.settings.0,
        })
        .collect())
}

/// Stores a new filter.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    owner_id: Uuid,
    input: &WallFilterInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO noc_wall_filters (id, name, owner_id, is_shared, settings)
         VALUES ($1, $2, $3, $4, $5)",
        id,
        input.name,
        owner_id,
        input.is_shared,
        Json(&input.settings) as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed filter.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    input: &WallFilterInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE noc_wall_filters
         SET name = $2, is_shared = $3, settings = $4, updated_at = now() WHERE id = $1",
        id,
        input.name,
        input.is_shared,
        Json(&input.settings) as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes a filter.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM noc_wall_filters WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}
