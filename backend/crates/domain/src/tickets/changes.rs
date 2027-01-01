//! What the change log keeps of a ticket.

use serde::Serialize;

use super::Ticket;
use crate::{change_log::Changes, fields::Details};

/// A ticket in the words that people see, without colours and ids.
#[derive(Serialize)]
struct LoggedTicket<'a> {
    subject: &'a str,
    description: Option<&'a str>,
    #[serde(rename = "type")]
    type_name: &'a str,
    status: &'a str,
    priority: &'a str,
    team: Option<&'a str>,
    project: Option<&'a str>,
    location: Option<&'a str>,
    link: Option<&'a str>,
    assigned_to: Vec<&'a str>,
    tags: &'a [String],
    merged_into: Option<&'a str>,
    /// Only noted once it is true, because most tickets start without it.
    shown_to_customer: Option<bool>,
    /// Only noted once there is somebody, like the line above.
    emailed_to: Option<&'a [String]>,
    details: &'a Details,
}

impl<'a> From<&'a Ticket> for LoggedTicket<'a> {
    fn from(ticket: &'a Ticket) -> Self {
        Self {
            subject: &ticket.subject,
            description: ticket.description.as_deref(),
            type_name: &ticket.type_name,
            status: &ticket.status_name,
            priority: &ticket.priority_name,
            team: ticket.team_name.as_deref(),
            project: ticket.project_name.as_deref(),
            location: ticket.location_name.as_deref(),
            link: ticket.link_code.as_deref(),
            assigned_to: ticket
                .assignees
                .iter()
                .map(|person| person.full_name.as_str())
                .collect(),
            tags: &ticket.tags,
            merged_into: ticket.merged_into_code.as_deref(),
            shown_to_customer: ticket.is_for_customer.then_some(true),
            emailed_to: (!ticket.email_addresses.is_empty())
                .then_some(ticket.email_addresses.as_slice()),
            details: &ticket.details,
        }
    }
}

/// Compares two versions of a ticket. Pass `None` for one that is new or gone.
pub fn ticket_changes(before: Option<&Ticket>, after: Option<&Ticket>) -> Changes {
    Changes::between(
        before.map(LoggedTicket::from).as_ref(),
        after.map(LoggedTicket::from).as_ref(),
    )
}
