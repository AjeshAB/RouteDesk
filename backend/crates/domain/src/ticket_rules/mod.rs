//! Rules that change tickets by themselves: "when this happens, if this is true,
//! do that".
//!
//! Each rule acts once for each event, in the order that people set. What one
//! rule does never starts another one, so rules cannot chase each other.

mod action;
mod rule;
mod trigger;

pub use action::RuleAction;
pub use rule::{TicketRule, TicketRuleInput};
pub use trigger::{RuleField, RuleTrigger, changed_fields};
