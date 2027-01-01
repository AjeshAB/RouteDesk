//! Teams of staff, and who leads them.

mod absence;
mod position;
mod sharing;
mod team;

pub use absence::StaffAbsence;
pub use position::{TeamPlace, TeamPosition};
pub use sharing::{TeamSharing, TicketSharing};
pub use team::{Team, TeamInput, TeamMember};
