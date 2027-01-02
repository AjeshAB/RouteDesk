//! How a role is returned.

use chrono::{DateTime, Utc};
use domain::{access::Portal, roles::Role};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

/// A role and what it allows.
#[derive(Serialize, ToSchema)]
pub struct RoleResponse {
    /// Role id.
    id: Uuid,
    /// Unique name.
    name: String,
    /// What the role is for.
    description: String,
    /// Portal the role opens.
    portal: Portal,
    /// True for Admin, which cannot be changed or removed.
    is_protected: bool,
    /// Keys of what the role allows.
    permissions: Vec<String>,
    /// Whether people with the role must sign in with a code from an app.
    requires_two_factor: bool,
    /// How many users hold it.
    user_count: i64,
    /// When it was last changed.
    updated_at: DateTime<Utc>,
}

impl From<Role> for RoleResponse {
    fn from(role: Role) -> Self {
        Self {
            permissions: role.permissions.keys(),
            id: role.id,
            name: role.name,
            description: role.description,
            portal: role.portal,
            is_protected: role.is_protected,
            requires_two_factor: role.requires_two_factor,
            user_count: role.user_count,
            updated_at: role.updated_at,
        }
    }
}
