//! The open ticket about a link, read from the columns of a lateral join that
//! live monitoring and the NOC wall share.

use domain::tickets::LinkTicket;
use uuid::Uuid;

/// The columns of the joined ticket. All are empty when the link has none.
pub(crate) struct TicketColumns {
    /// Ticket id.
    pub id: Option<Uuid>,
    /// Readable code.
    pub code: Option<String>,
    /// What it is about.
    pub subject: Option<String>,
    /// Name of its status.
    pub status_name: Option<String>,
    /// Colour of its status.
    pub status_colour: Option<String>,
    /// Its priority.
    pub priority_id: Option<Uuid>,
    /// Name of its priority.
    pub priority_name: Option<String>,
    /// Colour of its priority.
    pub priority_colour: Option<String>,
    /// How many open tickets the link has, this one included.
    pub total: Option<i64>,
}

impl TicketColumns {
    /// The ticket, if the link has one.
    pub(crate) fn into_ticket(self) -> Option<LinkTicket> {
        Some(LinkTicket {
            id: self.id?,
            code: self.code?,
            subject: self.subject?,
            status_name: self.status_name?,
            status_colour: self.status_colour?,
            priority_id: self.priority_id?,
            priority_name: self.priority_name?,
            priority_colour: self.priority_colour?,
            other_count: self.total? - 1,
        })
    }
}
