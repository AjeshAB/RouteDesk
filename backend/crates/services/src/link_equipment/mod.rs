//! Devices on a link.

mod create_equipment;
mod delete_equipment;
mod list_equipment;
mod shared;
mod update_equipment;

pub use create_equipment::create_equipment;
pub use delete_equipment::delete_equipment;
pub use list_equipment::list_equipment;
pub use update_equipment::update_equipment;
