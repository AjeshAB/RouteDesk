//! Tickets that have the same value in one field.

use serde::Serialize;
use utoipa::ToSchema;

use super::Ticket;

/// The tickets of one column of the board, or under one heading of the list.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TicketGroup {
    /// What they have in common: an id, a name or a choice. Empty for tickets
    /// where the field is empty.
    pub value: Option<String>,
    /// How many there are.
    pub total: i64,
    /// The first of them.
    pub tickets: Vec<Ticket>,
}
