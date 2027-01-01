//! Locations: the sites of a project.

mod create_location;
mod delete_location;
mod get_location;
mod list_locations;
mod shared;
mod update_location;

pub(crate) use create_location::add_location;
pub use create_location::create_location;
pub use delete_location::delete_location;
pub use get_location::get_location;
pub use list_locations::list_locations;
pub(crate) use shared::load_location;
pub use update_location::update_location;
