//! People to call about a project, a location, an ISP or a link.

mod create_contact;
mod delete_contact;
mod list_contacts;
mod shared;
mod update_contact;

pub use create_contact::create_contact;
pub use delete_contact::delete_contact;
pub use list_contacts::list_contacts;
pub use update_contact::update_contact;
