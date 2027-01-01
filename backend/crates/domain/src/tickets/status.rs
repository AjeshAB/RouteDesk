//! Statuses, which people define themselves.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::TicketColour;
use crate::{
    fields::RecordFields,
    shared::{DomainError, Validator, stored_enum, tidy, tidy_required},
};

stored_enum! {
    /// What a status means to RouteDesk, whatever its name is.
    pub enum StatusGroup {
        /// Somebody has to work on the ticket.
        Open = "open",
        /// The ticket waits for something.
        Paused = "paused",
        /// The ticket is done.
        Resolved = "resolved",
    }
}

impl StatusGroup {
    /// Every group.
    pub const ALL: [Self; 3] = [Self::Open, Self::Paused, Self::Resolved];

    /// Its name on screen.
    pub fn label(self) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::Paused => "Paused",
            Self::Resolved => "Resolved",
        }
    }
}

/// Where a ticket can stand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct TicketStatus {
    /// Status id.
    pub id: Uuid,
    /// Everything that can change.
    #[serde(flatten)]
    pub input: TicketStatusInput,
}

/// What an administrator enters for a status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TicketStatusInput {
    /// Unique name.
    pub name: String,
    /// What customers read instead. Empty for the same name.
    pub customer_name: Option<String>,
    /// Its colour.
    pub colour: TicketColour,
    /// What it means.
    pub group: StatusGroup,
    /// Place in lists, lowest first.
    pub position: i32,
    /// Whether changing to it needs a note.
    pub requires_note: bool,
    /// Keys of the details that a ticket needs to have this status. Those that
    /// its type does not ask for are left out.
    #[serde(default)]
    pub required_fields: Vec<String>,
    /// Whether tickets can change to it. Those that have it keep it.
    pub is_active: bool,
}

impl TicketStatusInput {
    /// Cleans and checks the input. `fields` are those of tickets.
    pub fn checked(mut self, fields: &RecordFields) -> Result<Self, DomainError> {
        self.required_fields.sort_unstable();
        self.required_fields.dedup();
        let input = Self {
            name: tidy_required(&self.name),
            customer_name: tidy(self.customer_name),
            ..self
        };
        Validator::default()
            .text("name", &input.name, 40)
            .optional_text("customer_name", input.customer_name.as_ref(), 40)
            .check(
                "required_fields",
                input
                    .required_fields
                    .iter()
                    .all(|key| fields.find(key).is_some()),
                "Choose from the fields of tickets.",
            )
            .finish()?;
        Ok(input)
    }
}
