//! The open ticket about a link, as live monitoring and the NOC wall show it.

use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

/// The open ticket about a link, so that nobody raises a second one and its
/// priority can be raised from where the problem shows.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct LinkTicket {
    /// Ticket id.
    pub id: Uuid,
    /// Readable code, such as T-1001.
    pub code: String,
    /// What it is about.
    pub subject: String,
    /// Name of its status.
    pub status_name: String,
    /// Colour of its status.
    pub status_colour: String,
    /// Its priority.
    pub priority_id: Uuid,
    /// Name of its priority.
    pub priority_name: String,
    /// Colour of its priority.
    pub priority_colour: String,
    /// How many other open tickets the link has besides this one.
    pub other_count: i64,
}
