//! Kinds of timeline entry besides a plain note, which people define themselves.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::{DomainError, Validator, tidy_required};

/// A kind of timeline entry, such as "Called the ISP".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct TicketEntryType {
    /// Id of the kind.
    pub id: Uuid,
    /// Everything that can change.
    #[serde(flatten)]
    pub input: TicketEntryTypeInput,
}

/// What an administrator enters for a kind of entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TicketEntryTypeInput {
    /// Unique name.
    pub name: String,
    /// Place in lists, lowest first.
    pub position: i32,
    /// Whether it asks how long it took.
    pub has_duration: bool,
    /// Whether it is offered for new entries.
    pub is_active: bool,
}

impl TicketEntryTypeInput {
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
