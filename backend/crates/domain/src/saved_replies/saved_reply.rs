//! A ready-made answer, and filling it in for a ticket.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    shared::{
        DomainError, Validator, explain_placeholder, fill_in, tidy_required, unknown_placeholder,
    },
    tickets::Ticket,
};

/// Every placeholder that a prepared text about a ticket can use.
pub const PLACEHOLDERS: [&str; 9] = [
    "ticket", "subject", "status", "project", "location", "link", "circuit", "isp", "me",
];

/// A ready-made answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct SavedReply {
    /// Its id.
    pub id: Uuid,
    /// Everything that can change.
    #[serde(flatten)]
    pub input: SavedReplyInput,
}

/// What an administrator enters for a ready-made answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct SavedReplyInput {
    /// Unique name, which only staff see.
    pub name: String,
    /// The text, with placeholders such as `{location}`.
    pub body: String,
}

impl SavedReplyInput {
    /// Cleans and checks the input.
    pub fn checked(self) -> Result<Self, DomainError> {
        let input = Self {
            name: tidy_required(&self.name),
            body: tidy_required(&self.body),
        };
        let mut validator = Validator::default();
        if let Some(name) = unknown_placeholder(&input.body, &PLACEHOLDERS) {
            validator.check("body", false, &explain_placeholder(name, &PLACEHOLDERS));
        }
        validator
            .text("name", &input.name, 80)
            .text("body", &input.body, 5000)
            .finish()?;
        Ok(input)
    }
}

/// Fills in a prepared text for a ticket. `me` is who writes it.
pub fn write_for_ticket(text: &str, ticket: &Ticket, me: &str) -> String {
    let optional = |value: &Option<String>| value.clone().unwrap_or_default();
    fill_in(text, &PLACEHOLDERS, |name| match name {
        "ticket" => ticket.code.clone(),
        "subject" => ticket.subject.clone(),
        "status" => ticket.status_name.clone(),
        "project" => optional(&ticket.project_name),
        "location" => optional(&ticket.location_name),
        "link" => optional(&ticket.link_code),
        "circuit" => optional(&ticket.link_circuit),
        "isp" => optional(&ticket.isp_name),
        "me" => me.to_owned(),
        _ => String::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_placeholders_are_fine() {
        let input = |body: &str| SavedReplyInput {
            name: "Hello".to_owned(),
            body: body.to_owned(),
        };
        assert!(input("At {location}, {me}").checked().is_ok());
        assert!(input("At {password}").checked().is_err());
        assert!(input(" ").checked().is_err());
    }
}
