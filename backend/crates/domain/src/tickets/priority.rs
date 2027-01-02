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

/// The most urgent priority that tickets can get: the active one that comes
/// first. A boost gives a ticket this one. Empty if none is active.
pub fn top_priority(priorities: &[TicketPriority]) -> Option<&TicketPriority> {
    priorities
        .iter()
        .filter(|priority| priority.input.is_active)
        .min_by_key(|priority| priority.input.position)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn priority(name: &str, position: i32, is_active: bool) -> TicketPriority {
        TicketPriority {
            id: Uuid::now_v7(),
            input: TicketPriorityInput {
                name: name.to_owned(),
                colour: TicketColour::Red,
                position,
                is_active,
            },
        }
    }

    #[test]
    fn the_top_priority_is_the_first_active_one() {
        let priorities = [
            priority("Low", 3, true),
            priority("Emergency", 0, false),
            priority("Urgent", 1, true),
            priority("Normal", 2, true),
        ];
        assert_eq!(
            top_priority(&priorities).map(|found| found.input.name.as_str()),
            Some("Urgent")
        );
    }

    #[test]
    fn there_is_no_top_priority_without_an_active_one() {
        assert!(top_priority(&[priority("Old", 0, false)]).is_none());
        assert!(top_priority(&[]).is_none());
    }
}
