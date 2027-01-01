//! Projects: one for each customer.

mod create_project;
mod delete_project;
mod get_project;
mod list_projects;
mod shared;
mod update_project;

pub use create_project::create_project;
pub use delete_project::delete_project;
pub use get_project::get_project;
pub use list_projects::list_projects;
pub(crate) use shared::load_project;
pub use update_project::update_project;
