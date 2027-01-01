//! Tickets as customers see them.
//!
//! Customers get records of their own instead of a [`Ticket`](super::Ticket)
//! with parts taken out. What a ticket gains later stays with staff unless
//! somebody adds it here.

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{StatusGroup, TicketColour, TicketIcon};
use crate::fields::Details;

/// A ticket as its customer sees it.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CustomerTicket {
    /// Ticket id.
    pub id: Uuid,
    /// Readable code, such as TKT-1042.
    pub code: String,
    /// What it is about, in one line.
    pub subject: String,
    /// The whole story.
    pub description: Option<String>,
    /// Name of its type.
    pub type_name: String,
    /// Picture of its type.
    pub type_icon: TicketIcon,
    /// Name of its status, in the words for customers.
    pub status_name: String,
    /// Colour of its status.
    pub status_colour: TicketColour,
    /// What its status means.
    pub status_group: StatusGroup,
    /// Name of the project.
    pub project_name: String,
    /// The location it is about.
    pub location_id: Option<Uuid>,
    /// Name of that location.
    pub location_name: Option<String>,
    /// The link it is about.
    pub link_id: Option<Uuid>,
    /// Code of that link.
    pub link_code: Option<String>,
    /// Details that are for customers.
    pub details: Details,
    /// Whether staff wrote last.
    pub is_answered: bool,
    /// Code of the ticket that goes on in place of this one.
    pub merged_into_code: Option<String>,
    /// That ticket.
    pub merged_into_id: Option<Uuid>,
    /// Until when a reply opens the closed ticket again. Empty while it is open.
    pub can_reply_until: Option<DateTime<Utc>>,
    /// When it was raised.
    pub created_at: DateTime<Utc>,
    /// When it last changed or got a reply.
    pub updated_at: DateTime<Utc>,
    /// When it was done.
    pub resolved_at: Option<DateTime<Utc>>,
}

/// Until when a reply opens a closed ticket again.
pub fn reopens_until(resolved_at: DateTime<Utc>, reopen_days: i32) -> DateTime<Utc> {
    resolved_at + Duration::days(reopen_days.into())
}

/// What a customer enters for a ticket. Priority and team come from the type.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CustomerTicketInput {
    /// Kind of request.
    pub type_id: Uuid,
    /// What it is about, in one line.
    pub subject: String,
    /// The whole story.
    pub description: Option<String>,
    /// The project. Follows from the location or link if there is one.
    pub project_id: Option<Uuid>,
    /// The location it is about.
    pub location_id: Option<Uuid>,
    /// The link it is about.
    pub link_id: Option<Uuid>,
    /// Optional details.
    #[serde(default)]
    pub details: Details,
}

/// A type of ticket that customers can raise.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CustomerTicketType {
    /// Type id.
    pub id: Uuid,
    /// Its name.
    pub name: String,
    /// What it is for.
    pub description: String,
    /// Its picture.
    pub icon: TicketIcon,
    /// Keys of the details that it does not ask for.
    pub hidden_fields: Vec<String>,
}

/// A message between the customer and staff.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CustomerReply {
    /// Id of the message.
    pub id: Uuid,
    /// The text.
    pub body: String,
    /// Whether staff wrote it. Customers do not learn who it was.
    pub is_from_staff: bool,
    /// Who of the customer wrote it. Empty for staff.
    pub author_name: Option<String>,
    /// When it was written.
    pub created_at: DateTime<Utc>,
    /// When it was last corrected.
    pub edited_at: Option<DateTime<Utc>>,
}

/// What a customer enters as a reply.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CustomerReplyInput {
    /// The text.
    pub body: String,
}
