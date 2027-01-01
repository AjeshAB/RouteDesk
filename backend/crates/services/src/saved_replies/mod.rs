//! Ready-made answers for customers.

mod create_saved_reply;
mod delete_saved_reply;
mod list_saved_replies;
mod list_written_replies;
mod shared;
mod update_saved_reply;

pub use create_saved_reply::create_saved_reply;
pub use delete_saved_reply::delete_saved_reply;
pub use list_saved_replies::list_saved_replies;
pub use list_written_replies::list_written_replies;
pub use update_saved_reply::update_saved_reply;
