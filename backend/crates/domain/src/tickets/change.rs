//! One change to several tickets at once.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{fields::Details, shared::DomainError};

/// Most tickets of one change, which is also the largest page of a list.
const MAX_TICKETS: usize = 100;

/// What changes.
#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TicketChange {
    /// Moves to another status.
    Status {
        /// The new status.
        status_id: Uuid,
        /// Why, if the status insists on it.
        note: Option<String>,
        /// Details that the status insists on.
        #[serde(default)]
        details: Details,
    },
    /// Gets another priority.
    Priority {
        /// The new priority.
        priority_id: Uuid,
    },
    /// Gets another type.
    Type {
        /// The new type.
        type_id: Uuid,
    },
    /// Goes to another team.
    Team {
        /// The new team. Empty for none.
        team_id: Option<Uuid>,
    },
    /// Gets other people.
    Assignees {
        /// Everyone who works on it from now on.
        user_ids: Vec<Uuid>,
    },
    /// Gets tags on top of those it has.
    AddTags {
        /// The tags.
        tags: Vec<String>,
    },
    /// Loses tags.
    RemoveTags {
        /// The tags.
        tags: Vec<String>,
    },
    /// Gets other optional details. An empty value removes one.
    Details {
        /// The details.
        details: Details,
    },
}

/// A wish to change several tickets in the same way.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct TicketsChange {
    /// The tickets.
    pub ticket_ids: Vec<Uuid>,
    /// What changes.
    pub change: TicketChange,
}

impl TicketsChange {
    /// Checks how many there are and leaves out repeated ones.
    pub fn checked(mut self) -> Result<Self, DomainError> {
        self.ticket_ids.sort_unstable();
        self.ticket_ids.dedup();
        if self.ticket_ids.is_empty() || self.ticket_ids.len() > MAX_TICKETS {
            return Err(DomainError::field(
                "ticket_ids",
                format!("Choose between 1 and {MAX_TICKETS} tickets."),
            ));
        }
        Ok(self)
    }
}

/// Why a ticket stayed as it was.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TicketProblem {
    /// The ticket.
    pub ticket_id: Uuid,
    /// Its code. Empty if it does not exist any more.
    pub code: Option<String>,
    /// The reason, in words for people.
    pub message: String,
}

/// What came of it. Each ticket either changes or has a problem.
#[derive(Debug, Clone, Default, Serialize, ToSchema)]
pub struct TicketsChanged {
    /// How many tickets changed.
    pub changed_count: usize,
    /// Those that did not.
    pub problems: Vec<TicketProblem>,
}
