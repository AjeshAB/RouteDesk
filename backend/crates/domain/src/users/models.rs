//! User records.

use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::access::Portal;

/// A role as shown on a user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct RoleSummary {
    /// Role id.
    pub id: Uuid,
    /// Role name.
    pub name: String,
    /// Portal the role opens.
    pub portal: Portal,
    /// Whether this is the protected Admin role.
    pub is_protected: bool,
}

/// A project as shown on a customer's login.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct UserProject {
    /// Project id.
    pub id: Uuid,
    /// Project name.
    pub name: String,
}

/// A person who can log in. Never carries the password hash.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct User {
    /// User id.
    pub id: Uuid,
    /// Login name.
    pub email: String,
    /// Name shown in the product.
    pub full_name: String,
    /// Whether the person can log in.
    pub is_active: bool,
    /// Whether they still use a temporary password.
    pub must_change_password: bool,
    /// When they last logged in.
    pub last_login_at: Option<DateTime<Utc>>,
    /// When the account was created.
    pub created_at: DateTime<Utc>,
    /// Their roles, by name.
    pub roles: Vec<RoleSummary>,
    /// The projects a customer login can see, by name. Empty for staff, who are
    /// not limited to projects.
    pub projects: Vec<UserProject>,
}

/// Limits a list of users. Empty fields do not limit anything.
#[derive(Debug, Clone, Default)]
pub struct UserFilter {
    /// Part of a name or email.
    pub search: Option<String>,
    /// Only active, or only deactivated, users.
    pub is_active: Option<bool>,
    /// Only users with this role.
    pub role_id: Option<Uuid>,
}
