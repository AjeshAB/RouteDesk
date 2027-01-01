//! The helpdesk: tickets, what happens to them, and the lists that shape them.
//!
//! People invent their own statuses, types and priorities. Rules therefore never
//! depend on a name, only on the [`StatusGroup`] that each status belongs to.

mod assignment;
mod change_status;
mod changes;
mod colour;
mod entry;
mod entry_type;
mod options;
mod priority;
mod settings;
mod status;
mod ticket;
mod ticket_type;

pub use assignment::{Assignment, TicketCandidate};
pub use change_status::{StatusChange, check_required_details};
pub use changes::ticket_changes;
pub use colour::TicketColour;
pub use entry::{TicketEntry, TicketEntryInput, TimelineChange, TimelineItem};
pub use entry_type::{TicketEntryType, TicketEntryTypeInput};
pub use options::TicketOptions;
pub use priority::{TicketPriority, TicketPriorityInput};
pub use settings::{TicketSettings, TicketSettingsInput};
pub use status::{StatusGroup, TicketStatus, TicketStatusInput};
pub use ticket::{Ticket, TicketFilter, TicketInput, TicketPerson};
pub use ticket_type::{StatusMove, TicketIcon, TicketType, TicketTypeInput};
