//! The `isps` table.

use domain::{
    fields::Details,
    isps::{Isp, IspInput},
};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

/// Lists every ISP, by name.
pub async fn list(conn: &mut PgConnection) -> sqlx::Result<Vec<Isp>> {
    select(conn, None).await
}

/// Loads one ISP.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Isp>> {
    Ok(select(conn, Some(id)).await?.pop())
}

/// Loads ISPs. With `id`, only that one.
async fn select(conn: &mut PgConnection, id: Option<Uuid>) -> sqlx::Result<Vec<Isp>> {
    let rows = sqlx::query!(
        r#"SELECT id, name, is_active, details AS "details: Json<Details>",
                  (SELECT count(*) FROM links WHERE isp_id = isps.id) AS "link_count!"
           FROM isps
           WHERE $1::uuid IS NULL OR id = $1
           ORDER BY lower(name)"#,
        id
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| Isp {
            id: row.id,
            name: row.name,
            is_active: row.is_active,
            details: row.details.0,
            link_count: row.link_count,
        })
        .collect())
}

/// Stores a new ISP.
pub async fn insert(conn: &mut PgConnection, id: Uuid, input: &IspInput) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO isps (id, name, is_active, details) VALUES ($1, $2, $3, $4)",
        id,
        input.name,
        input.is_active,
        Json(&input.details) as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed ISP.
pub async fn update(conn: &mut PgConnection, id: Uuid, input: &IspInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE isps SET name = $2, is_active = $3, details = $4 WHERE id = $1",
        id,
        input.name,
        input.is_active,
        Json(&input.details) as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes an ISP with its contacts. Fails if it supplies a link.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM isps WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}
