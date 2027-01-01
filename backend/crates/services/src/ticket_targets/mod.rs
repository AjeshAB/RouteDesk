//! Time targets: how long a first reply and the work may take.

mod create_ticket_target;
mod delete_ticket_target;
mod list_ticket_targets;
mod shared;
mod update_ticket_target;

pub use create_ticket_target::create_ticket_target;
pub use delete_ticket_target::delete_ticket_target;
pub use list_ticket_targets::list_ticket_targets;
pub use update_ticket_target::update_ticket_target;
