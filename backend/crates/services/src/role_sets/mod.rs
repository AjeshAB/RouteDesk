//! Managing role sets.
//!
//! Role sets share the permissions of the roles module, because deciding which
//! roles belong together is part of the same job.

mod create_role_set;
mod delete_role_set;
mod list_role_sets;
mod shared;
mod update_role_set;

pub use create_role_set::create_role_set;
pub use delete_role_set::delete_role_set;
pub use list_role_sets::list_role_sets;
pub use update_role_set::update_role_set;
