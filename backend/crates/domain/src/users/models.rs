//! User records.

use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{access::Portal, teams::TeamPosition};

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

/// A team as shown on a user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct UserTeam {
    /// Team id.
    pub id: Uuid,
    /// Team name.
    pub name: String,
    /// What the user is there.
    pub position: TeamPosition,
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
    /// Whether they sign in with a code from an authenticator app.
    pub two_factor_enabled: bool,
    /// Whether one of their roles insists on that.
    pub two_factor_required: bool,
    /// When they last logged in.
    pub last_login_at: Option<DateTime<Utc>>,
    /// When the account was created.
    pub created_at: DateTime<Utc>,
    /// The roles they were given directly, by name.
    pub roles: Vec<RoleSummary>,
    /// The teams they are in, by name. Each gives the role of their position.
    pub teams: Vec<UserTeam>,
    /// The projects a customer login can see, by name. Empty for staff, who are
    /// not limited to projects.
    pub projects: Vec<UserProject>,
}

impl User {
    /// Whether they have to set up two-step sign-in before anything else.
    pub fn must_set_up_two_factor(&self) -> bool {
        self.two_factor_required && !self.two_factor_enabled
    }
}

/// Limits a list of users. Empty fields do not limit anything.
#[derive(Debug, Clone, Default)]
pub struct UserFilter {
    /// Part of a name or email.
    pub search: Option<String>,
    /// Only active, or only deactivated, users.
    pub is_active: Option<bool>,
    /// Only users with this role, given directly or by a team.
    pub role_id: Option<Uuid>,
    /// Only users in this team.
    pub team_id: Option<Uuid>,
}
