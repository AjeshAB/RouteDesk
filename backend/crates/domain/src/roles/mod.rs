//! Roles, which are named sets of permissions, and role sets, which are named
//! bundles of roles.

mod role;
mod role_set;

pub use role::{Role, RoleInput};
pub use role_set::{RoleSet, RoleSetInput};
