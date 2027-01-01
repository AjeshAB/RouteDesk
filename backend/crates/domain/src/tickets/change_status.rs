//! Moving a ticket to another status.

use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{TicketStatus, TicketType};
use crate::{
    fields::{Details, RecordFields},
    shared::{DomainError, Validator, tidy},
};

/// A request to change the status of a ticket.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct StatusChange {
    /// The status the person saw, so that two people cannot move it at once.
    pub from_status_id: Uuid,
    /// The new status.
    pub to_status_id: Uuid,
    /// A note for the timeline. Some statuses insist on one.
    pub note: Option<String>,
    /// Details to fill in at the same time. Others stay as they are.
    #[serde(default)]
    pub details: Details,
}

impl StatusChange {
    /// Cleans the request and checks that a ticket of this type, whose status is
    /// now `current`, can take it.
    pub fn checked(
        self,
        current: Uuid,
        to: &TicketStatus,
        ticket_type: &TicketType,
    ) -> Result<Self, DomainError> {
        if current != self.from_status_id {
            return Err(DomainError::Conflict(
                "Somebody else changed the status in the meantime. Reload the ticket and try again."
                    .to_owned(),
            ));
        }
        if current == to.id {
            return Err(DomainError::Conflict(format!(
                "The ticket already has the status {}.",
                to.input.name
            )));
        }
        if !to.input.is_active || !ticket_type.input.allows(current, to.id) {
            return Err(DomainError::Conflict(format!(
                "A ticket of the type {} cannot change to {} now.",
                ticket_type.input.name, to.input.name
            )));
        }
        let note = tidy(self.note);
        Validator::default()
            .check(
                "note",
                !to.input.requires_note || note.is_some(),
                "This status needs a note.",
            )
            .optional_text("note", note.as_ref(), super::entry::MAX_BODY)
            .finish()?;
        Ok(Self { note, ..self })
    }
}

/// Checks that a ticket has the details that its status insists on. `fields` are
/// those that its type asks for.
pub fn check_required_details(
    status: &TicketStatus,
    fields: &RecordFields,
    details: &Details,
) -> Result<(), DomainError> {
    let mut validator = Validator::default();
    for key in &status.input.required_fields {
        let is_asked_for = fields.find(key).is_some_and(|field| field.rule.is_shown);
        validator.check(
            key.clone(),
            !is_asked_for || details.has(key),
            &format!("The status {} needs this.", status.input.name),
        );
    }
    validator.finish()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{
        fields::RecordKind,
        tickets::{StatusGroup, options::tests::options},
    };

    fn change(from: u128, to: u128, note: &str) -> StatusChange {
        StatusChange {
            from_status_id: Uuid::from_u128(from),
            to_status_id: Uuid::from_u128(to),
            note: Some(note.to_owned()),
            details: Details::default(),
        }
    }

    #[test]
    fn refuses_what_is_outdated_or_switched_off() {
        let options = options();
        let (kind, mut closed) = (&options.types[0], options.statuses[2].clone());
        let current = Uuid::from_u128(1);
        assert!(change(1, 3, "").checked(current, &closed, kind).is_ok());
        assert!(change(2, 3, "").checked(current, &closed, kind).is_err());
        closed.input.is_active = false;
        assert!(change(1, 3, "").checked(current, &closed, kind).is_err());
    }

    #[test]
    fn a_status_can_insist_on_a_note() {
        let options = options();
        let (kind, mut paused) = (&options.types[0], options.statuses[1].clone());
        assert_eq!(paused.input.group, StatusGroup::Paused);
        paused.input.requires_note = true;
        let current = Uuid::from_u128(1);
        assert!(change(1, 2, "  ").checked(current, &paused, kind).is_err());
        let checked = change(1, 2, " Waits ").checked(current, &paused, kind);
        assert_eq!(checked.unwrap().note.as_deref(), Some("Waits"));
    }

    #[test]
    fn a_status_can_insist_on_details_that_the_type_asks_for() {
        let mut closed = options().statuses.remove(2);
        closed.input.required_fields = vec!["cause".to_owned()];
        let fields = RecordFields::new(RecordKind::Ticket, &[], &[]);
        let none = Details::default();
        assert!(check_required_details(&closed, &fields, &none).is_err());
        let filled = serde_json::from_value(json!({ "cause": "Fibre cut" })).unwrap();
        assert!(check_required_details(&closed, &fields, &filled).is_ok());
        let fields = fields.hiding(&["cause".to_owned()]);
        assert!(check_required_details(&closed, &fields, &none).is_ok());
    }
}
