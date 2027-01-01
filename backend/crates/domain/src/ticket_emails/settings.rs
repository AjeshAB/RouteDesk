//! What customers are emailed about, and what emails become.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::TicketEmailEvent;
use crate::{
    shared::{
        DomainError, Validator, explain_placeholder, fill_in, tidy_required, unknown_placeholder,
    },
    tickets::{Ticket, TicketType},
};

/// What customers are emailed about, and what emails become.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct TicketEmailSettings {
    /// Id of the settings, for the change log.
    pub id: Uuid,
    /// Everything that can change.
    #[serde(flatten)]
    pub input: TicketEmailSettingsInput,
}

/// One kind of email to customers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TicketEmailMessage {
    /// When it is sent.
    pub event: TicketEmailEvent,
    /// Whether it is sent at all.
    pub is_on: bool,
    /// The text, with placeholders such as `{ticket}`.
    pub text: String,
}

/// What an administrator can set for emails about tickets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TicketEmailSettingsInput {
    /// The type of a ticket that somebody raises by email.
    pub type_id: Uuid,
    /// Whether anyone can raise tickets by email. Otherwise only people with a
    /// login, and contacts.
    pub accepts_anyone: bool,
    /// What customers are emailed, one message for each event.
    pub messages: Vec<TicketEmailMessage>,
}

impl TicketEmailSettingsInput {
    /// The message for an event, if it is switched on.
    pub fn message_for(&self, event: TicketEmailEvent) -> Option<&TicketEmailMessage> {
        let mut messages = self.messages.iter();
        messages.find(|message| message.event == event && message.is_on)
    }

    /// Cleans and checks the input against every type there is.
    pub fn checked(self, types: &[TicketType]) -> Result<Self, DomainError> {
        let mut messages = Vec::new();
        let mut validator = Validator::default();
        validator.check(
            "type_id",
            types
                .iter()
                .any(|item| item.id == self.type_id && item.input.is_active),
            "Choose a type that is in use.",
        );
        for event in TicketEmailEvent::ALL {
            let mut given = self.messages.iter().filter(|it| it.event == event);
            let (Some(message), None) = (given.next(), given.next()) else {
                return Err(DomainError::field("messages", "Send each message once."));
            };
            // Names the input on screen.
            let field = format!("text_{}", event.as_str());
            let text = tidy_required(&message.text);
            let known = event.placeholders();
            if let Some(name) = unknown_placeholder(&text, known) {
                validator.check(field.clone(), false, &explain_placeholder(name, known));
            }
            validator
                .check(field.clone(), !text.is_empty(), "This field is required.")
                .check(
                    field.clone(),
                    text.chars().count() <= 5000,
                    "Use 5000 characters or fewer.",
                )
                .check(
                    field,
                    event != TicketEmailEvent::Replied || text.contains("{message}"),
                    "Write {message} where the answer belongs.",
                );
            messages.push(TicketEmailMessage {
                event,
                is_on: message.is_on,
                text,
            });
        }
        validator.finish()?;
        Ok(Self { messages, ..self })
    }
}

impl TicketEmailMessage {
    /// Writes the message for a ticket. `status` is what customers call its status,
    /// and `message` what somebody answered.
    pub fn write(&self, ticket: &Ticket, status: &str, message: &str) -> String {
        let optional = |value: &Option<String>| value.clone().unwrap_or_default();
        fill_in(&self.text, self.event.placeholders(), |name| match name {
            "ticket" => ticket.code.clone(),
            "subject" => ticket.subject.clone(),
            "status" => status.to_owned(),
            "project" => optional(&ticket.project_name),
            "location" => optional(&ticket.location_name),
            "link" => optional(&ticket.link_code),
            "circuit" => optional(&ticket.link_circuit),
            "message" => message.to_owned(),
            _ => String::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(texts: [&str; 4]) -> TicketEmailSettingsInput {
        let messages = TicketEmailEvent::ALL.into_iter().zip(texts);
        TicketEmailSettingsInput {
            type_id: Uuid::nil(),
            accepts_anyone: true,
            messages: messages
                .map(|(event, text)| TicketEmailMessage {
                    event,
                    is_on: event == TicketEmailEvent::Replied,
                    text: text.to_owned(),
                })
                .collect(),
        }
    }

    fn problems(input: TicketEmailSettingsInput) -> Vec<String> {
        let Err(DomainError::Validation(problems)) = input.checked(&[]) else {
            panic!("expected a validation error");
        };
        problems.keys().map(ToString::to_string).collect()
    }

    #[test]
    fn checks_every_text() {
        // There is no type in this test, so that is always wrong.
        let fine = settings(["{ticket}", "{subject}", "{message}", "{status}"]);
        assert_eq!(problems(fine), ["type_id"]);
        let wrong = settings(["{message}", " ", "Hello", "{password}"]);
        let fields = [
            "text_added",
            "text_closed",
            "text_received",
            "text_replied",
            "type_id",
        ];
        assert_eq!(problems(wrong), fields);
    }

    #[test]
    fn finds_only_messages_that_are_on() {
        let input = settings(["a", "b", "{message}", "d"]);
        assert!(input.message_for(TicketEmailEvent::Replied).is_some());
        assert!(input.message_for(TicketEmailEvent::Closed).is_none());
    }
}
