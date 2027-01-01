//! The `role_sets` table and the roles in each set.

use std::collections::HashMap;

use domain::{
    roles::{RoleSet, RoleSetInput},
    users::RoleSummary,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// Lists role sets by name. With `id`, only that set.
async fn select(conn: &mut PgConnection, id: Option<Uuid>) -> sqlx::Result<Vec<RoleSet>> {
    let sets = sqlx::query!(
        "SELECT id, name, description FROM role_sets
         WHERE $1::uuid IS NULL OR id = $1
         ORDER BY lower(name)",
        id
    )
    .fetch_all(&mut *conn)
    .await?;

    let role_rows = sqlx::query!(
        "SELECT role_set_roles.role_set_id, roles.id, roles.name, roles.portal, roles.is_protected
         FROM role_set_roles
         JOIN roles ON roles.id = role_set_roles.role_id
         WHERE $1::uuid IS NULL OR role_set_roles.role_set_id = $1
         ORDER BY lower(roles.name)",
        id
    )
    .fetch_all(conn)
    .await?;

    let mut roles_by_set: HashMap<Uuid, Vec<RoleSummary>> = HashMap::new();
    for row in role_rows {
        roles_by_set
            .entry(row.role_set_id)
            .or_default()
            .push(RoleSummary {
                id: row.id,
                name: row.name,
                portal: parse_stored(&row.portal)?,
                is_protected: row.is_protected,
            });
    }

    Ok(sets
        .into_iter()
        .map(|set| RoleSet {
            roles: roles_by_set.remove(&set.id).unwrap_or_default(),
            id: set.id,
            name: set.name,
            description: set.description,
        })
        .collect())
}

/// Lists every role set.
pub async fn list(conn: &mut PgConnection) -> sqlx::Result<Vec<RoleSet>> {
    select(conn, None).await
}

/// Loads one role set.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<RoleSet>> {
    Ok(select(conn, Some(id)).await?.pop())
}

/// Stores a new role set.
pub async fn insert(conn: &mut PgConnection, id: Uuid, input: &RoleSetInput) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO role_sets (id, name, description) VALUES ($1, $2, $3)",
        id,
        input.name,
        input.description
    )
    .execute(&mut *conn)
    .await?;
    replace_roles(conn, id, &input.role_ids).await
}

/// Stores a changed role set.
pub async fn update(conn: &mut PgConnection, id: Uuid, input: &RoleSetInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE role_sets SET name = $2, description = $3, updated_at = now() WHERE id = $1",
        id,
        input.name,
        input.description
    )
    .execute(&mut *conn)
    .await?;
    replace_roles(conn, id, &input.role_ids).await
}

/// Removes a role set. Users keep the roles they were given through it.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM role_sets WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Replaces the roles in a set.
async fn replace_roles(
    conn: &mut PgConnection,
    role_set_id: Uuid,
    role_ids: &[Uuid],
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM role_set_roles WHERE role_set_id = $1",
        role_set_id
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query!(
        "INSERT INTO role_set_roles (role_set_id, role_id) SELECT $1, unnest($2::uuid[])",
        role_set_id,
        role_ids
    )
    .execute(conn)
    .await?;
    Ok(())
}
