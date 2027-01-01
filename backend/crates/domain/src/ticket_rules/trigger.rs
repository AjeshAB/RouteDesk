//! What starts a rule.

use crate::{shared::stored_enum, tickets::Ticket};

stored_enum! {
    /// What starts a rule.
    pub enum RuleTrigger {
        /// A ticket was raised, by whomever.
        Created = "created",
        /// A ticket was changed.
        Changed = "changed",
        /// A customer wrote.
        CustomerReplied = "customer_replied",
        /// Nobody did anything for some time.
        Silent = "silent",
        /// Most of the time of a target is used up.
        DueSoon = "due_soon",
        /// The time of a target is over.
        Late = "late",
    }
}

stored_enum! {
    /// Something about a ticket whose change can start a rule.
    pub enum RuleField {
        /// The status.
        Status = "status",
        /// The priority.
        Priority = "priority",
        /// The type.
        Type = "type",
        /// The team.
        Team = "team",
        /// The people who work on it.
        Assignees = "assignees",
    }
}

/// Lists what differs between two versions of a ticket.
pub fn changed_fields(before: &Ticket, after: &Ticket) -> Vec<RuleField> {
    [
        (RuleField::Status, before.status_id != after.status_id),
        (RuleField::Priority, before.priority_id != after.priority_id),
        (RuleField::Type, before.type_id != after.type_id),
        (RuleField::Team, before.team_id != after.team_id),
        (RuleField::Assignees, before.assignees != after.assignees),
    ]
    .into_iter()
    .filter_map(|(field, is_changed)| is_changed.then_some(field))
    .collect()
}
