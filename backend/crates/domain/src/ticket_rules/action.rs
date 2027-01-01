//! What a rule does.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    fields::Details,
    saved_replies::PLACEHOLDERS,
    shared::{explain_placeholder, unknown_placeholder},
};

/// Longest text that a rule can write.
const MAX_TEXT: usize = 2000;
/// Most people or tags that one action can name.
const MAX_NAMES: usize = 20;

/// One thing that a rule does.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RuleAction {
    /// Gives the ticket another priority.
    Priority {
        /// The priority.
        priority_id: Uuid,
    },
    /// Passes the ticket to a team, which shares it out as usual.
    Team {
        /// The team.
        team_id: Uuid,
    },
    /// Assigns the ticket to people, in place of those who had it.
    Assign {
        /// The people.
        user_ids: Vec<Uuid>,
    },
    /// Moves the ticket to another status.
    Status {
        /// The status.
        status_id: Uuid,
    },
    /// Fills in optional details.
    Details {
        /// The details.
        details: Details,
    },
    /// Adds tags.
    AddTags {
        /// The tags.
        tags: Vec<String>,
    },
    /// Writes an internal note.
    Note {
        /// The text, with the placeholders of saved replies.
        text: String,
    },
    /// Sends a saved reply to the customer.
    Reply {
        /// The saved reply.
        saved_reply_id: Uuid,
    },
    /// Tells staff.
    Notify {
        /// Tells the leads of this team.
        leads_of: Option<Uuid>,
        /// Tells the people who work on the ticket.
        #[serde(default)]
        assignees: bool,
        /// Tells these people.
        #[serde(default)]
        user_ids: Vec<Uuid>,
        /// What to say, with the placeholders of saved replies.
        text: String,
    },
}

impl RuleAction {
    /// What is wrong with it, as far as that can be seen without the database.
    pub(super) fn problem(&self) -> Option<String> {
        let text_problem = |text: &str| {
            if text.trim().is_empty() {
                Some("Write the text of every note and message.".to_owned())
            } else if text.chars().count() > MAX_TEXT {
                Some(format!("Use {MAX_TEXT} characters or fewer for each text."))
            } else {
                unknown_placeholder(text, &PLACEHOLDERS)
                    .map(|name| explain_placeholder(name, &PLACEHOLDERS))
            }
        };
        match self {
            Self::Priority { .. }
            | Self::Team { .. }
            | Self::Status { .. }
            | Self::Reply { .. } => None,
            Self::Assign { user_ids } => (user_ids.is_empty() || user_ids.len() > MAX_NAMES)
                .then(|| "Choose the people who get the ticket.".to_owned()),
            Self::Details { details } => details
                .is_empty()
                .then(|| "Choose the field to fill in.".to_owned()),
            Self::AddTags { tags } => (tags.is_empty() || tags.len() > MAX_NAMES)
                .then(|| "Enter at least one tag.".to_owned()),
            Self::Note { text } => text_problem(text),
            Self::Notify {
                leads_of,
                assignees,
                user_ids,
                text,
            } => {
                let nobody = leads_of.is_none() && !assignees && user_ids.is_empty();
                if nobody || user_ids.len() > MAX_NAMES {
                    Some("Choose who is told.".to_owned())
                } else {
                    text_problem(text)
                }
            }
        }
    }
}
