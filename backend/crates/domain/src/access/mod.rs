//! Who may do what.
//!
//! The [`catalogue`] lists every module and its permissions. A role is a set of
//! those permissions. An [`Actor`] is a signed-in person with the combined
//! permissions of all their roles.

mod actor;
pub mod catalogue;
mod permission;
mod permission_set;
mod portal;

pub use actor::Actor;
pub use catalogue::{Action, Audience, Module, ModuleGroup};
pub use permission::Permission;
pub use permission_set::PermissionSet;
pub use portal::Portal;
