//! Who decides who works on a ticket.

use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    access::{Actor, catalogue::tickets},
    shared::DomainError,
};

/// Someone who can be assigned to a ticket.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TicketCandidate {
    /// User id.
    pub id: Uuid,
    /// Their name.
    pub full_name: String,
    /// How many tickets they work on that are not done.
    pub open_ticket_count: i64,
}

/// A wish to change who works on a ticket.
pub struct Assignment<'a> {
    /// The people before.
    pub before: &'a [Uuid],
    /// The people after.
    pub after: &'a [Uuid],
    /// Whether the ticket has a team.
    pub has_team: bool,
    /// Whether the person who wishes it leads that team.
    pub is_lead: bool,
}

impl Assignment<'_> {
    /// Who would join.
    pub fn added(&self) -> impl Iterator<Item = Uuid> {
        self.after
            .iter()
            .filter(|id| !self.before.contains(id))
            .copied()
    }

    /// Checks that a person may decide this.
    ///
    /// Leads decide within their own team, and an Admin everywhere. Everyone who
    /// works on tickets can take one that nobody has, and can step back.
    pub fn require_allowed(&self, actor: &Actor) -> Result<(), DomainError> {
        let can_assign = actor.require(tickets::ASSIGN).is_ok();
        if actor.is_admin || can_assign && (self.is_lead || !self.has_team) {
            return Ok(());
        }
        actor.require_any(&[tickets::EDIT, tickets::ASSIGN])?;
        let me = actor.user_id;
        let takes_it = self.before.is_empty() && self.after == [me];
        let steps_back = self.before.contains(&me)
            && self.added().next().is_none()
            && self
                .before
                .iter()
                .all(|id| *id == me || self.after.contains(id));
        if takes_it || steps_back || self.before == self.after {
            return Ok(());
        }
        Err(DomainError::Forbidden(
            "Only a Lead of this team can assign the ticket. You can take it yourself while \
             nobody has it."
                .to_owned(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::{Permission, Portal};

    const ME: Uuid = Uuid::from_u128(1);
    const OTHER: Uuid = Uuid::from_u128(2);

    fn is_allowed(
        permissions: &[Permission],
        is_lead: bool,
        before: &[Uuid],
        after: &[Uuid],
    ) -> bool {
        let actor = Actor {
            user_id: ME,
            portal: Portal::Operations,
            is_admin: false,
            permissions: permissions.iter().copied().collect(),
        };
        Assignment {
            before,
            after,
            has_team: true,
            is_lead,
        }
        .require_allowed(&actor)
        .is_ok()
    }

    #[test]
    fn leads_decide_in_their_own_team_only() {
        let lead = [tickets::EDIT, tickets::ASSIGN];
        assert!(is_allowed(&lead, true, &[], &[OTHER]));
        assert!(!is_allowed(&lead, false, &[], &[OTHER]));
        // Leading a team is not enough without the permission.
        assert!(!is_allowed(&[tickets::EDIT], true, &[], &[OTHER]));
    }

    #[test]
    fn everyone_can_take_a_free_ticket_and_step_back() {
        let employee = [tickets::EDIT];
        assert!(is_allowed(&employee, false, &[], &[ME]));
        assert!(is_allowed(&employee, false, &[ME, OTHER], &[OTHER]));
        assert!(!is_allowed(&employee, false, &[OTHER], &[ME]));
        assert!(!is_allowed(&employee, false, &[OTHER], &[OTHER, ME]));
        assert!(!is_allowed(&employee, false, &[ME, OTHER], &[]));
        assert!(!is_allowed(&[tickets::VIEW], false, &[], &[ME]));
    }
}
