//! Ticket types, which people define themselves.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    fields::RecordFields,
    shared::{DomainError, Validator, stored_enum, tidy_required},
};

stored_enum! {
    /// A picture that stands for a type.
    pub enum TicketIcon {
        /// A cable.
        Cable = "cable",
        /// A plug that is pulled out.
        Unplug = "unplug",
        /// A receipt.
        Receipt = "receipt",
        /// A speech bubble.
        Message = "message",
        /// A wrench.
        Wrench = "wrench",
        /// A shield.
        Shield = "shield",
        /// A van.
        Truck = "truck",
        /// A pin on a map.
        MapPin = "map_pin",
    }
}

/// An allowed change from one status to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct StatusMove {
    /// The status before.
    pub from: Uuid,
    /// The status after.
    pub to: Uuid,
}

/// A kind of work that tickets are for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct TicketType {
    /// Type id.
    pub id: Uuid,
    /// Name of the default team.
    pub default_team_name: Option<String>,
    /// Name of the default priority.
    pub default_priority_name: String,
    /// Everything that can change.
    #[serde(flatten)]
    pub input: TicketTypeInput,
}

/// What an administrator enters for a type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TicketTypeInput {
    /// Unique name.
    pub name: String,
    /// What it is for.
    pub description: String,
    /// Its picture.
    pub icon: TicketIcon,
    /// Place in lists, lowest first.
    pub position: i32,
    /// The team that new tickets go to. Empty for none.
    pub default_team_id: Option<Uuid>,
    /// The priority that new tickets get.
    pub default_priority_id: Uuid,
    /// The statuses it uses. Empty for all.
    #[serde(default)]
    pub status_ids: Vec<Uuid>,
    /// The status changes it allows. Empty for all.
    #[serde(default)]
    pub moves: Vec<StatusMove>,
    /// Keys of the details that it does not ask for.
    #[serde(default)]
    pub hidden_fields: Vec<String>,
    /// Whether customers can raise it, and see new tickets of it.
    #[serde(default)]
    pub is_for_customers: bool,
    /// Whether new tickets can have it.
    pub is_active: bool,
}

impl TicketTypeInput {
    /// Cleans and checks the input. `fields` are those of tickets.
    pub fn checked(mut self, fields: &RecordFields) -> Result<Self, DomainError> {
        self.status_ids.sort_unstable();
        self.status_ids.dedup();
        self.hidden_fields.sort_unstable();
        self.hidden_fields.dedup();
        // A move that the type has no use for is left over from a status that
        // was just taken out.
        let status_ids = self.status_ids.clone();
        let is_used = |id: &Uuid| status_ids.is_empty() || status_ids.contains(id);
        self.moves
            .retain(|step| step.from != step.to && is_used(&step.from) && is_used(&step.to));
        let input = Self {
            name: tidy_required(&self.name),
            description: tidy_required(&self.description),
            ..self
        };
        Validator::default()
            .text("name", &input.name, 40)
            .check(
                "description",
                input.description.chars().count() <= 200,
                "Use 200 characters or fewer.",
            )
            .check(
                "hidden_fields",
                input
                    .hidden_fields
                    .iter()
                    .all(|key| fields.find(key).is_some()),
                "Choose from the fields of tickets.",
            )
            .finish()?;
        Ok(input)
    }

    /// Whether its tickets can have a status.
    pub fn uses(&self, status_id: Uuid) -> bool {
        self.status_ids.is_empty() || self.status_ids.contains(&status_id)
    }

    /// Whether its tickets can change from one status to another.
    ///
    /// A ticket whose status the type does not use, because its type was
    /// changed, can go anywhere. It would be stuck otherwise.
    pub fn allows(&self, from: Uuid, to: Uuid) -> bool {
        self.uses(to)
            && (self.moves.is_empty()
                || !self.uses(from)
                || self
                    .moves
                    .iter()
                    .any(|step| step.from == from && step.to == to))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{fields::RecordKind, tickets::options::tests::options};

    fn input(status_ids: &[u128], moves: &[(u128, u128)]) -> TicketTypeInput {
        TicketTypeInput {
            status_ids: status_ids.iter().copied().map(Uuid::from_u128).collect(),
            moves: moves
                .iter()
                .map(|(from, to)| StatusMove {
                    from: Uuid::from_u128(*from),
                    to: Uuid::from_u128(*to),
                })
                .collect(),
            ..options().types.remove(0).input
        }
    }

    #[test]
    fn without_limits_every_move_is_allowed() {
        assert!(input(&[], &[]).allows(Uuid::from_u128(1), Uuid::from_u128(3)));
    }

    #[test]
    fn only_listed_moves_are_allowed() {
        let item = input(&[1, 2, 3], &[(1, 2), (2, 3)]);
        let allows = |from, to| item.allows(Uuid::from_u128(from), Uuid::from_u128(to));
        assert!(allows(1, 2));
        assert!(!allows(1, 3));
        // Status 7 belongs to the type the ticket had before.
        assert!(allows(7, 3));
        assert!(!allows(1, 7));
    }

    #[test]
    fn moves_of_unused_statuses_are_dropped() {
        let fields = RecordFields::new(RecordKind::Ticket, &[], &[]);
        let checked = input(&[1, 3], &[(1, 3), (1, 2), (3, 3)]).checked(&fields);
        assert_eq!(checked.unwrap().moves, input(&[], &[(1, 3)]).moves);
    }
}
