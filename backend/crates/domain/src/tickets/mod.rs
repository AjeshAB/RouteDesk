//! The helpdesk: tickets, what happens to them, and the lists that shape them.
//!
//! People invent their own statuses, types and priorities. Rules therefore never
//! depend on a name, only on the [`StatusGroup`] that each status belongs to.

mod assignment;
mod change;
mod change_status;
mod changes;
mod clock;
mod colour;
mod condition;
mod customer_ticket;
mod entry;
mod entry_type;
mod field;
mod group;
mod link_follow;
mod link_ticket;
mod options;
mod payment_tickets;
mod priority;
mod query;
mod settings;
mod status;
mod tag;
mod ticket;
mod ticket_type;
mod times;
mod value;
mod view;

pub use assignment::{Assignment, TicketCandidate};
pub use change::{TicketChange, TicketProblem, TicketsChange, TicketsChanged};
pub use change_status::{StatusChange, check_required_details};
pub use changes::ticket_changes;
pub use clock::{ClockTarget, ClockedTicket, TicketClock, TicketDeadline};
pub use colour::TicketColour;
pub use condition::{TicketCondition, TicketOperator};
pub use customer_ticket::{
    CustomerReply, CustomerReplyInput, CustomerTicket, CustomerTicketInput, CustomerTicketType,
    reopens_until,
};
pub use entry::{
    EntryEmails, TicketEntry, TicketEntryInput, TimelineChange, TimelineItem, TimelineStep,
};
pub use entry_type::{TicketEntryType, TicketEntryTypeInput};
pub use field::{TicketField, TicketFieldSource, TicketFields, TicketProperty};
pub use group::TicketGroup;
pub use link_follow::{FollowStep, can_follow};
pub use link_ticket::LinkTicket;
pub use options::TicketOptions;
pub use payment_tickets::{PaymentInTicket, PaymentStep, payment_steps};
pub use priority::{TicketPriority, TicketPriorityInput, top_priority};
pub use query::{TicketFilter, TicketPlace, TicketQuery, TicketSort, TicketTest, TicketViewer};
pub use settings::{StageTeam, TicketSettings, TicketSettingsInput};
pub use status::{StatusGroup, TicketStatus, TicketStatusInput};
pub use tag::checked_tags;
pub use ticket::{Ticket, TicketInput, TicketPerson};
pub use ticket_type::{StatusMove, TicketIcon, TicketType, TicketTypeInput};
pub use times::{TicketTimes, TimeState};
pub use value::TicketValue;
pub use view::{TicketLayout, TicketView, TicketViewInput, TicketViewSettings};
