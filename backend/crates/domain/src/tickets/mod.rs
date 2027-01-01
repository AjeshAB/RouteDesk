//! The helpdesk: tickets, what happens to them, and the lists that shape them.
//!
//! People invent their own statuses, types and priorities. Rules therefore never
//! depend on a name, only on the [`StatusGroup`] that each status belongs to.

mod assignment;
mod change;
mod change_status;
mod changes;
mod colour;
mod condition;
mod entry;
mod entry_type;
mod field;
mod group;
mod options;
mod priority;
mod query;
mod settings;
mod status;
mod tag;
mod ticket;
mod ticket_type;
mod value;
mod view;

pub use assignment::{Assignment, TicketCandidate};
pub use change::{TicketChange, TicketProblem, TicketsChange, TicketsChanged};
pub use change_status::{StatusChange, check_required_details};
pub use changes::ticket_changes;
pub use colour::TicketColour;
pub use condition::{TicketCondition, TicketOperator};
pub use entry::{TicketEntry, TicketEntryInput, TimelineChange, TimelineItem};
pub use entry_type::{TicketEntryType, TicketEntryTypeInput};
pub use field::{TicketField, TicketFieldSource, TicketFields, TicketProperty};
pub use group::TicketGroup;
pub use options::TicketOptions;
pub use priority::{TicketPriority, TicketPriorityInput};
pub use query::{TicketFilter, TicketQuery, TicketSort, TicketTest, TicketViewer};
pub use settings::{TicketSettings, TicketSettingsInput};
pub use status::{StatusGroup, TicketStatus, TicketStatusInput};
pub use tag::checked_tags;
pub use ticket::{Ticket, TicketInput, TicketPerson};
pub use ticket_type::{StatusMove, TicketIcon, TicketType, TicketTypeInput};
pub use value::TicketValue;
pub use view::{TicketLayout, TicketView, TicketViewInput, TicketViewSettings};
