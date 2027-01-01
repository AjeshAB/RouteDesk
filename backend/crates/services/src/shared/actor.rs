//! Loading what a person may do.

use domain::access::{Actor, PermissionSet};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::ServiceResult;

/// Adds up the roles of a person. Returns nothing for somebody without any.
pub(crate) async fn load_actor(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> ServiceResult<Option<Actor>> {
    let roles = db::roles::list_for_user(conn, user_id).await?;
    // All roles of a user share one portal, so the first one decides.
    let Some(portal) = roles.first().map(|role| role.portal) else {
        return Ok(None);
    };
    let permissions: PermissionSet = roles
        .iter()
        .flat_map(|role| role.permissions.iter())
        .collect();
    Ok(Some(Actor {
        user_id,
        portal,
        is_admin: roles.iter().any(|role| role.is_protected),
        permissions,
    }))
}
