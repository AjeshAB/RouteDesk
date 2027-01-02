//! A named set of permissions.

use chrono::{DateTime, Utc};

use uuid::Uuid;

use crate::{
    access::{PermissionSet, Portal},
    shared::{DomainError, Validator},
};

/// A role that can be given to users.
///
/// Apart from the protected Admin role, no role is special in code. The presets
/// that ship with RouteDesk can be changed or removed like any other.
#[derive(Debug, Clone)]
pub struct Role {
    /// Role id.
    pub id: Uuid,
    /// Unique name.
    pub name: String,
    /// What the role is for.
    pub description: String,
    /// Portal the role opens. Fixed once created.
    pub portal: Portal,
    /// True only for Admin, which always holds every permission and cannot be
    /// changed or removed, so the system can never lock everyone out.
    pub is_protected: bool,
    /// What the role allows.
    pub permissions: PermissionSet,
    /// Whether people with this role must sign in with a code from an app.
    pub requires_two_factor: bool,
    /// How many users hold it.
    pub user_count: i64,
    /// When it was last changed.
    pub updated_at: DateTime<Utc>,
}

/// Details for a new or changed role, cleaned and checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleInput {
    /// Unique name.
    pub name: String,
    /// What the role is for. May be empty.
    pub description: String,
    /// What the role allows.
    pub permissions: PermissionSet,
}

impl RoleInput {
    /// Cleans and checks raw input for a role of the given portal.
    pub fn new(
        name: &str,
        description: &str,
        permission_keys: &[String],
        portal: Portal,
    ) -> Result<Self, DomainError> {
        Validator::default()
            .text("name", name, 60)
            .check(
                "description",
                description.trim().chars().count() <= 200,
                "Use 200 characters or fewer.",
            )
            .check(
                "permissions",
                !permission_keys.is_empty(),
                "Choose at least one permission.",
            )
            .finish()?;

        Ok(Self {
            name: name.trim().to_owned(),
            description: description.trim().to_owned(),
            permissions: PermissionSet::for_role(permission_keys, portal)?,
        })
    }
}
