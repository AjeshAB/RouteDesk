//! Time targets, and which one counts for a ticket.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::{DomainError, Validator};

/// Longest target: a year of days and nights.
const MAX_MINUTES: i32 = 366 * 24 * 60;

/// How long tickets of one kind may take.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct TicketTarget {
    /// Target id.
    pub id: Uuid,
    /// Name of the project.
    pub project_name: Option<String>,
    /// Name of the type.
    pub type_name: Option<String>,
    /// Name of the priority.
    pub priority_name: Option<String>,
    /// Name of the calendar.
    pub calendar_name: String,
    /// Everything that can change.
    #[serde(flatten)]
    pub input: TicketTargetInput,
}

/// What an administrator enters for a target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TicketTargetInput {
    /// The project whose tickets it is for. Empty for all.
    pub project_id: Option<Uuid>,
    /// The type of ticket that it is for. Empty for all.
    pub type_id: Option<Uuid>,
    /// The priority that it is for. Empty for all.
    pub priority_id: Option<Uuid>,
    /// The hours that count.
    pub calendar_id: Uuid,
    /// Minutes until the customer has a first reply. Empty for no target.
    pub first_reply_minutes: Option<i32>,
    /// Minutes until the work is done. Empty for no target.
    pub resolution_minutes: Option<i32>,
}

impl TicketTargetInput {
    /// Checks the input.
    pub fn checked(self) -> Result<Self, DomainError> {
        let is_fine = |minutes: Option<i32>| {
            minutes.is_none_or(|minutes| (1..=MAX_MINUTES).contains(&minutes))
        };
        let message = "Enter a time between a minute and a year.";
        Validator::default()
            .check(
                "first_reply_minutes",
                is_fine(self.first_reply_minutes),
                message,
            )
            .check(
                "resolution_minutes",
                is_fine(self.resolution_minutes),
                message,
            )
            .check(
                "resolution_minutes",
                self.first_reply_minutes.is_some() || self.resolution_minutes.is_some(),
                "Enter at least one of the two times.",
            )
            .finish()?;
        Ok(self)
    }
}

/// Finds the target that counts for a ticket: the project's own comes first, then
/// that of the type, then the company's. Between two at the same level, the one
/// that names the priority wins.
pub fn closest_target(
    targets: &[TicketTarget],
    project_id: Option<Uuid>,
    type_id: Uuid,
    priority_id: Uuid,
) -> Option<&TicketTarget> {
    let fits = |wanted: Option<Uuid>, actual: Option<Uuid>| wanted.is_none() || wanted == actual;
    targets
        .iter()
        .filter(|target| {
            fits(target.input.project_id, project_id)
                && fits(target.input.type_id, Some(type_id))
                && fits(target.input.priority_id, Some(priority_id))
        })
        .max_by_key(|target| {
            (
                target.input.project_id.is_some(),
                target.input.type_id.is_some(),
                target.input.priority_id.is_some(),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACME: Uuid = Uuid::from_u128(1);
    const LINK_DOWN: Uuid = Uuid::from_u128(2);
    const HIGH: Uuid = Uuid::from_u128(3);
    const OTHER: Uuid = Uuid::from_u128(4);

    fn target(
        number: u128,
        project_id: Option<Uuid>,
        type_id: Option<Uuid>,
        priority_id: Option<Uuid>,
    ) -> TicketTarget {
        TicketTarget {
            id: Uuid::from_u128(number),
            project_name: None,
            type_name: None,
            priority_name: None,
            calendar_name: String::new(),
            input: TicketTargetInput {
                project_id,
                type_id,
                priority_id,
                calendar_id: Uuid::nil(),
                first_reply_minutes: Some(30),
                resolution_minutes: None,
            },
        }
    }

    #[test]
    fn the_project_beats_the_type_and_the_type_beats_the_company() {
        let targets = [
            target(10, None, None, Some(HIGH)),
            target(11, None, Some(LINK_DOWN), None),
            target(12, Some(ACME), None, None),
            target(13, None, Some(LINK_DOWN), Some(HIGH)),
        ];
        let closest = |project, kind, priority| {
            closest_target(&targets, project, kind, priority).map(|target| target.id.as_u128())
        };
        assert_eq!(closest(Some(ACME), LINK_DOWN, HIGH), Some(12));
        assert_eq!(closest(Some(OTHER), LINK_DOWN, HIGH), Some(13));
        assert_eq!(closest(None, LINK_DOWN, OTHER), Some(11));
        assert_eq!(closest(None, OTHER, HIGH), Some(10));
        assert_eq!(closest(None, OTHER, OTHER), None);
    }

    #[test]
    fn a_target_needs_a_time() {
        let mut input = target(1, None, None, None).input;
        assert!(input.clone().checked().is_ok());
        input.first_reply_minutes = None;
        assert!(input.clone().checked().is_err());
        input.resolution_minutes = Some(0);
        assert!(input.checked().is_err());
    }
}
