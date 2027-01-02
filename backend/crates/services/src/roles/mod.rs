//! Managing roles.

mod create_role;
mod delete_role;
mod get_role;
mod list_roles;
mod require_two_factor;
mod shared;
mod update_role;

pub use create_role::create_role;
pub use delete_role::delete_role;
pub use get_role::get_role;
pub use list_roles::list_roles;
pub use require_two_factor::require_two_factor;
pub use update_role::update_role;
