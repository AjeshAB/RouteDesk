//! Priorities, which people define themselves.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::TicketColour;
use crate::shared::{DomainError, Validator, tidy_required};

/// How urgent a ticket can be.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct TicketPriority {
    /// Priority id.
    pub id: Uuid,
    /// Everything that can change.
    #[serde(flatten)]
    pub input: TicketPriorityInput,
}

/// What an administrator enters for a priority.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TicketPriorityInput {
    /// Unique name.
    pub name: String,
    /// Its colour.
    pub colour: TicketColour,
    /// Place in lists, the most urgent first.
    pub position: i32,
    /// Whether tickets can get it. Those that have it keep it.
    pub is_active: bool,
}

impl TicketPriorityInput {
    /// Cleans and checks the input.
    pub fn checked(self) -> Result<Self, DomainError> {
        let input = Self {
            name: tidy_required(&self.name),
            ..self
        };
        Validator::default()
            .text("name", &input.name, 40)
            .finish()?;
        Ok(input)
    }
}
