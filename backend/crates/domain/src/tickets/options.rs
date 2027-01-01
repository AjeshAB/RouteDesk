//! Everything that forms and filters of tickets offer.

use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    StatusGroup, TicketEntryType, TicketPriority, TicketSettings, TicketStatus, TicketType,
};
use crate::shared::DomainError;

/// The lists that shape tickets, including what is switched off, in order.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TicketOptions {
    /// Settings for every ticket.
    pub settings: TicketSettings,
    /// Statuses.
    pub statuses: Vec<TicketStatus>,
    /// Types.
    pub types: Vec<TicketType>,
    /// Priorities.
    pub priorities: Vec<TicketPriority>,
    /// Kinds of timeline entry besides a plain note.
    pub entry_types: Vec<TicketEntryType>,
}

impl TicketOptions {
    /// The status that a new ticket of this type gets: the one from the
    /// settings, or the type's first open one if it does not use that.
    pub fn starting_status(&self, ticket_type: &TicketType) -> Uuid {
        let preferred = self.settings.input.new_status_id;
        if ticket_type.input.uses(preferred) {
            return preferred;
        }
        self.statuses
            .iter()
            .find(|status| {
                status.input.is_active
                    && status.input.group == StatusGroup::Open
                    && ticket_type.input.uses(status.id)
            })
            .map_or(preferred, |status| status.id)
    }

    /// The status that a ticket of this type gets when it is opened again.
    pub fn reopening_status(&self, ticket_type: &TicketType) -> Uuid {
        let preferred = self.settings.input.reopen_status_id;
        if ticket_type.input.uses(preferred) {
            preferred
        } else {
            self.starting_status(ticket_type)
        }
    }

    /// The status with which RouteDesk ends a ticket of this type by itself.
    pub fn closing_status(&self, ticket_type: &TicketType) -> Result<Uuid, DomainError> {
        self.statuses
            .iter()
            .filter(|status| status.input.is_active && ticket_type.input.uses(status.id))
            .find(|status| status.input.group == StatusGroup::Resolved)
            .map(|status| status.id)
            .ok_or_else(|| {
                DomainError::Conflict("This type of ticket has no status to close it.".to_owned())
            })
    }

    /// Checks that tickets can still start, pause and end after a change to the
    /// statuses or types.
    pub fn check_usable(&self) -> Result<(), DomainError> {
        let in_use = |group| {
            self.statuses
                .iter()
                .filter(move |status| status.input.is_active && status.input.group == group)
        };
        for group in StatusGroup::ALL {
            if in_use(group).next().is_none() {
                return Err(DomainError::Conflict(format!(
                    "The group {} needs at least one status in use. Add another one first.",
                    group.label()
                )));
            }
        }
        let settings = &self.settings.input;
        for (id, purpose) in [
            (settings.new_status_id, "new tickets"),
            (settings.reopen_status_id, "reopened tickets"),
        ] {
            if !in_use(StatusGroup::Open).any(|status| status.id == id) {
                return Err(DomainError::Conflict(format!(
                    "This is the status of {purpose}. Choose another one for them first."
                )));
            }
        }
        if !self.types.iter().any(|item| item.input.is_active) {
            return Err(DomainError::Conflict(
                "At least one ticket type has to be in use.".to_owned(),
            ));
        }
        for item in self.types.iter().filter(|item| item.input.is_active) {
            // A ticket does not have to wait, but it has to start and end.
            for group in [StatusGroup::Open, StatusGroup::Resolved] {
                if !in_use(group).any(|status| item.input.uses(status.id)) {
                    return Err(DomainError::Conflict(format!(
                        "The type {} needs at least one status in use from the group {}.",
                        item.input.name,
                        group.label()
                    )));
                }
            }
            let has_priority = self.priorities.iter().any(|priority| {
                priority.input.is_active && priority.id == item.input.default_priority_id
            });
            if !has_priority {
                return Err(DomainError::Conflict(format!(
                    "New tickets of the type {} get this priority. Choose another one for them \
                     first.",
                    item.input.name
                )));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::tickets::{
        TicketColour, TicketIcon, TicketPriorityInput, TicketSettingsInput, TicketStatusInput,
        TicketTypeInput,
    };

    /// A status with this number as its id.
    pub fn status(number: u128, group: StatusGroup) -> TicketStatus {
        TicketStatus {
            id: Uuid::from_u128(number),
            input: TicketStatusInput {
                name: format!("Status {number}"),
                customer_name: None,
                colour: TicketColour::Blue,
                group,
                position: 1,
                requires_note: false,
                required_fields: Vec::new(),
                is_active: true,
            },
        }
    }

    /// Three statuses, one of each group and with ids 1 to 3, and one type.
    pub fn options() -> TicketOptions {
        let priority = Uuid::from_u128(9);
        TicketOptions {
            settings: TicketSettings {
                id: Uuid::nil(),
                input: TicketSettingsInput {
                    code_prefix: "TKT".to_owned(),
                    new_status_id: Uuid::from_u128(1),
                    reopen_status_id: Uuid::from_u128(1),
                    reopen_days: 7,
                    connection_type_id: None,
                    link_down_type_id: None,
                    link_down_minutes: 5,
                    payment_type_id: None,
                    payment_days: 7,
                    warn_percent: 80,
                    stage_teams: Vec::new(),
                },
            },
            statuses: vec![
                status(1, StatusGroup::Open),
                status(2, StatusGroup::Paused),
                status(3, StatusGroup::Resolved),
            ],
            types: vec![TicketType {
                id: Uuid::from_u128(5),
                default_team_name: None,
                default_priority_name: "High".to_owned(),
                input: TicketTypeInput {
                    name: "Link down".to_owned(),
                    description: String::new(),
                    icon: TicketIcon::Unplug,
                    position: 1,
                    default_team_id: None,
                    default_priority_id: priority,
                    status_ids: Vec::new(),
                    moves: Vec::new(),
                    hidden_fields: Vec::new(),
                    is_for_customers: false,
                    is_active: true,
                },
            }],
            priorities: vec![TicketPriority {
                id: priority,
                input: TicketPriorityInput {
                    name: "High".to_owned(),
                    colour: TicketColour::Red,
                    position: 1,
                    is_active: true,
                },
            }],
            entry_types: Vec::new(),
        }
    }

    #[test]
    fn a_ticket_can_always_start_and_end() {
        assert_eq!(options().check_usable(), Ok(()));
        for index in 0..3 {
            let mut changed = options();
            changed.statuses[index].input.is_active = false;
            assert!(changed.check_usable().is_err(), "status {index}");
        }
        let mut changed = options();
        changed.types[0].input.status_ids = vec![Uuid::from_u128(1)];
        assert!(changed.check_usable().is_err());
        let mut changed = options();
        changed.priorities[0].input.is_active = false;
        assert!(changed.check_usable().is_err());
        let mut changed = options();
        changed.types[0].input.is_active = false;
        assert!(changed.check_usable().is_err());
    }

    #[test]
    fn the_status_of_new_tickets_stays_open_and_in_use() {
        let mut changed = options();
        changed.statuses.push(status(4, StatusGroup::Open));
        assert_eq!(changed.check_usable(), Ok(()));
        changed.statuses[0].input.is_active = false;
        assert!(changed.check_usable().is_err());
    }

    #[test]
    fn a_type_without_the_usual_first_status_starts_with_its_own() {
        let mut changed = options();
        changed.statuses.push(status(4, StatusGroup::Open));
        assert_eq!(
            changed.starting_status(&changed.types[0]),
            Uuid::from_u128(1)
        );
        changed.types[0].input.status_ids = vec![Uuid::from_u128(4), Uuid::from_u128(3)];
        assert_eq!(
            changed.starting_status(&changed.types[0]),
            Uuid::from_u128(4)
        );
    }
}
