//! Rules that change tickets by themselves.

mod create_ticket_rule;
mod delete_ticket_rule;
mod list_ticket_rules;
mod order_ticket_rules;
mod shared;
mod update_ticket_rule;

pub use create_ticket_rule::create_ticket_rule;
pub use delete_ticket_rule::delete_ticket_rule;
pub use list_ticket_rules::list_ticket_rules;
pub use order_ticket_rules::order_ticket_rules;
pub use update_ticket_rule::update_ticket_rule;
