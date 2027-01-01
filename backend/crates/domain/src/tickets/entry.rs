//! The timeline of a ticket.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use super::TicketEntryType;
use crate::links::Stage;
use crate::shared::{DomainError, Validator, tidy_required};

/// Longest note.
pub(super) const MAX_BODY: usize = 10_000;
/// Longest duration: a week.
const MAX_MINUTES: i32 = 7 * 24 * 60;

/// Something that a person wrote in the timeline. Customers only see replies.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TicketEntry {
    /// Entry id.
    pub id: Uuid,
    /// Kind of entry. Empty for a plain note.
    pub type_id: Option<Uuid>,
    /// Name of that kind.
    pub type_name: Option<String>,
    /// The text.
    pub body: String,
    /// How long it took.
    pub duration_minutes: Option<i32>,
    /// Who wrote it, and so who can correct it.
    pub author_id: Option<Uuid>,
    /// Whether it is a reply, which the customer sees.
    pub is_public: bool,
    /// Whether the customer wrote it.
    pub is_from_customer: bool,
    /// When it was last corrected.
    pub edited_at: Option<DateTime<Utc>>,
    /// Name and address of whoever wrote it by email.
    pub sender: Option<String>,
    /// What became of the emails that carry it.
    pub emails: EntryEmails,
}

/// Counts the emails that carry a reply to people.
#[derive(Debug, Clone, Copy, Default, Serialize, ToSchema)]
pub struct EntryEmails {
    /// Handed to the mail server.
    pub sent: i64,
    /// On their way, or tried again later.
    pub waiting: i64,
    /// Given up.
    pub failed: i64,
}

/// A change that RouteDesk noted by itself.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TimelineChange {
    /// What happened, such as `updated`.
    pub action: String,
    /// `{"field": {"from": old, "to": new}}`.
    pub changes: Value,
}

/// A step that the link of the ticket took.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TimelineStep {
    /// Stage before. Empty for the first one.
    pub from_stage: Option<Stage>,
    /// Stage after.
    pub to_stage: Stage,
    /// Why, or anything worth remembering.
    pub note: Option<String>,
}

/// One line of the timeline: an entry, a change, a step of the link or an alert
/// about it.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TimelineItem {
    /// Unique within the timeline.
    pub key: String,
    /// Who did it. Empty for RouteDesk itself, or if their account is gone.
    pub actor_name: Option<String>,
    /// The ticket rule that did it.
    pub rule_name: Option<String>,
    /// When it happened.
    pub created_at: DateTime<Utc>,
    /// What a person wrote.
    pub entry: Option<TicketEntry>,
    /// What changed.
    pub change: Option<TimelineChange>,
    /// A step that the link took.
    pub step: Option<TimelineStep>,
    /// Headline of an alert about the link.
    pub alert: Option<String>,
}

/// What a person enters for the timeline.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct TicketEntryInput {
    /// Kind of entry. Empty for a plain note.
    pub type_id: Option<Uuid>,
    /// The text.
    pub body: String,
    /// How long it took, for kinds that ask for it.
    pub duration_minutes: Option<i32>,
    /// Whether it is a reply, which the customer sees.
    #[serde(default)]
    pub is_public: bool,
    /// Colleagues who are told about this note.
    #[serde(default)]
    pub mentioned_ids: Vec<Uuid>,
}

impl TicketEntryInput {
    /// A plain note.
    pub fn note(body: String) -> Self {
        Self {
            type_id: None,
            body,
            duration_minutes: None,
            is_public: false,
            mentioned_ids: Vec::new(),
        }
    }

    /// A message between the customer and staff.
    pub fn reply(body: String) -> Self {
        Self {
            is_public: true,
            ..Self::note(body)
        }
    }

    /// Cleans and checks the input for this kind of entry.
    pub fn checked(self, entry_type: Option<&TicketEntryType>) -> Result<Self, DomainError> {
        let has_duration = entry_type.is_some_and(|kind| kind.input.has_duration);
        let input = Self {
            body: tidy_required(&self.body),
            duration_minutes: self.duration_minutes.filter(|_| has_duration),
            ..self
        };
        Validator::default()
            .text("body", &input.body, MAX_BODY)
            .check(
                "duration_minutes",
                input
                    .duration_minutes
                    .is_none_or(|minutes| (1..=MAX_MINUTES).contains(&minutes)),
                "Enter the minutes, up to a week.",
            )
            .finish()?;
        Ok(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tickets::TicketEntryTypeInput;

    #[test]
    fn only_some_kinds_have_a_duration() {
        let input = |minutes| TicketEntryInput {
            duration_minutes: Some(minutes),
            ..TicketEntryInput::note(" Rang twice ".to_owned())
        };
        let call = TicketEntryType {
            id: Uuid::nil(),
            input: TicketEntryTypeInput {
                name: "Called the ISP".to_owned(),
                position: 1,
                has_duration: true,
                is_active: true,
            },
        };
        let note = input(5).checked(None).unwrap();
        assert_eq!(
            (note.body.as_str(), note.duration_minutes),
            ("Rang twice", None)
        );
        let checked = input(5).checked(Some(&call)).unwrap();
        assert_eq!(checked.duration_minutes, Some(5));
        assert!(input(0).checked(Some(&call)).is_err());
    }
}
