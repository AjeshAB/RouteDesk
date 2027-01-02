//! The `roles` table and the permissions of each role.

use chrono::{DateTime, Utc};
use domain::{
    access::{PermissionSet, Portal},
    roles::{Role, RoleInput},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// A `roles` row with its permission keys and number of users.
struct RoleRow {
    id: Uuid,
    name: String,
    description: String,
    portal: String,
    is_protected: bool,
    requires_two_factor: bool,
    updated_at: DateTime<Utc>,
    permissions: Vec<String>,
    user_count: i64,
}

impl TryFrom<RoleRow> for Role {
    type Error = sqlx::Error;

    fn try_from(row: RoleRow) -> Result<Self, Self::Error> {
        Ok(Self {
            // Admin's permissions are never stored: it always holds all of them,
            // including those of modules added later.
            permissions: if row.is_protected {
                PermissionSet::all()
            } else {
                PermissionSet::from_stored(&row.permissions)
            },
            id: row.id,
            name: row.name,
            description: row.description,
            portal: parse_stored(&row.portal)?,
            is_protected: row.is_protected,
            requires_two_factor: row.requires_two_factor,
            user_count: row.user_count,
            updated_at: row.updated_at,
        })
    }
}

/// Lists roles by name with Admin first. With `ids`, only those roles.
async fn select(conn: &mut PgConnection, ids: Option<&[Uuid]>) -> sqlx::Result<Vec<Role>> {
    sqlx::query_as!(
        RoleRow,
        r#"SELECT id, name, description, portal, is_protected, requires_two_factor, updated_at,
                  ARRAY(SELECT permission FROM role_permissions
                        WHERE role_id = roles.id) AS "permissions!",
                  (SELECT count(*) FROM user_access_roles WHERE role_id = roles.id) AS "user_count!"
           FROM roles
           WHERE $1::uuid[] IS NULL OR id = ANY($1)
           ORDER BY is_protected DESC, lower(name)"#,
        ids
    )
    .fetch_all(conn)
    .await?
    .into_iter()
    .map(Role::try_from)
    .collect()
}

/// Lists every role.
pub async fn list(conn: &mut PgConnection) -> sqlx::Result<Vec<Role>> {
    select(conn, None).await
}

/// Loads the given roles. Ids that do not exist are left out.
pub async fn find_many(conn: &mut PgConnection, ids: &[Uuid]) -> sqlx::Result<Vec<Role>> {
    select(conn, Some(ids)).await
}

/// Loads one role.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Role>> {
    Ok(select(conn, Some(&[id])).await?.pop())
}

/// Loads every role a user has, given directly or by a team.
pub async fn list_for_user(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<Vec<Role>> {
    let ids = sqlx::query_scalar!(
        r#"SELECT role_id AS "role_id!" FROM user_access_roles WHERE user_id = $1"#,
        user_id
    )
    .fetch_all(&mut *conn)
    .await?;
    find_many(conn, &ids).await
}

/// Stores a new role.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    portal: Portal,
    input: &RoleInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO roles (id, name, description, portal) VALUES ($1, $2, $3, $4)",
        id,
        input.name,
        input.description,
        portal.as_str()
    )
    .execute(&mut *conn)
    .await?;
    replace_permissions(conn, id, &input.permissions).await
}

/// Stores changed details and permissions.
pub async fn update(conn: &mut PgConnection, id: Uuid, input: &RoleInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE roles SET name = $2, description = $3, updated_at = now() WHERE id = $1",
        id,
        input.name,
        input.description
    )
    .execute(&mut *conn)
    .await?;
    replace_permissions(conn, id, &input.permissions).await
}

/// Says whether people with the role must sign in with a code from an app.
pub async fn set_requires_two_factor(
    conn: &mut PgConnection,
    id: Uuid,
    requires_two_factor: bool,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE roles SET requires_two_factor = $2, updated_at = now() WHERE id = $1",
        id,
        requires_two_factor
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes a role. Fails if a user still holds it.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM roles WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Finds the protected Admin role and holds it until the transaction ends.
///
/// Changes that could remove an admin take this lock first, so two admins who
/// remove each other at the same moment are handled one after the other.
pub async fn lock_admin_role(conn: &mut PgConnection) -> sqlx::Result<Uuid> {
    sqlx::query_scalar!("SELECT id FROM roles WHERE is_protected FOR UPDATE")
        .fetch_one(conn)
        .await
}

/// Replaces the permissions of a role.
async fn replace_permissions(
    conn: &mut PgConnection,
    role_id: Uuid,
    permissions: &PermissionSet,
) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM role_permissions WHERE role_id = $1", role_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query!(
        "INSERT INTO role_permissions (role_id, permission) SELECT $1, unnest($2::text[])",
        role_id,
        &permissions.keys()
    )
    .execute(conn)
    .await?;
    Ok(())
}
