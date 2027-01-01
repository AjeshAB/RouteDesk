//! The `link_equipment` table.

use domain::{
    fields::Details,
    links::{Equipment, EquipmentInput},
};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

/// Lists the devices of a link, in the order they were added.
pub async fn list(conn: &mut PgConnection, link_id: Uuid) -> sqlx::Result<Vec<Equipment>> {
    select(conn, None, Some(link_id)).await
}

/// Loads one device.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Equipment>> {
    Ok(select(conn, Some(id), None).await?.pop())
}

/// Loads one device or those of one link.
async fn select(
    conn: &mut PgConnection,
    id: Option<Uuid>,
    link_id: Option<Uuid>,
) -> sqlx::Result<Vec<Equipment>> {
    let rows = sqlx::query!(
        r#"SELECT link_equipment.id, link_id, type_id, list_options.label AS type_name,
                  details AS "details: Json<Details>"
           FROM link_equipment
           JOIN list_options ON list_options.id = link_equipment.type_id
           WHERE ($1::uuid IS NULL OR link_equipment.id = $1)
             AND ($2::uuid IS NULL OR link_id = $2)
           ORDER BY link_equipment.created_at, link_equipment.id"#,
        id,
        link_id
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| Equipment {
            id: row.id,
            link_id: row.link_id,
            type_id: row.type_id,
            type_name: row.type_name,
            details: row.details.0,
        })
        .collect())
}

/// Stores a new device.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    link_id: Uuid,
    input: &EquipmentInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO link_equipment (id, link_id, type_id, details) VALUES ($1, $2, $3, $4)",
        id,
        link_id,
        input.type_id,
        Json(&input.details) as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed device.
pub async fn update(conn: &mut PgConnection, id: Uuid, input: &EquipmentInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE link_equipment SET type_id = $2, details = $3 WHERE id = $1",
        id,
        input.type_id,
        Json(&input.details) as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes a device.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM link_equipment WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}
