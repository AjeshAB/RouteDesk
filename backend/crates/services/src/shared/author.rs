//! Who changes a record.

use db::ticket_entries::EntryAuthor;
use domain::access::Actor;

/// Who changes a record: a person, a rule that a person set up, or RouteDesk
/// itself. Converts from an [`Actor`], so that services can pass theirs on.
#[derive(Clone, Copy, Default)]
pub(crate) struct Author<'a> {
    /// The person.
    pub actor: Option<&'a Actor>,
    /// Name of the ticket rule.
    pub rule_name: Option<&'a str>,
}

impl<'a> Author<'a> {
    /// RouteDesk itself.
    pub const ROUTEDESK: Self = Self {
        actor: None,
        rule_name: None,
    };

    /// A ticket rule.
    pub fn rule(name: &'a str) -> Self {
        Self {
            actor: None,
            rule_name: Some(name),
        }
    }

    /// The same as the author of an entry in a timeline.
    pub fn of_entry(self) -> EntryAuthor<'a> {
        EntryAuthor {
            user_id: self.actor.map(|actor| actor.user_id),
            rule_name: self.rule_name,
            is_customer: self.actor.is_some_and(Actor::is_customer),
        }
    }
}

impl<'a> From<&'a Actor> for Author<'a> {
    fn from(actor: &'a Actor) -> Self {
        Self {
            actor: Some(actor),
            rule_name: None,
        }
    }
}

impl<'a> From<Option<&'a Actor>> for Author<'a> {
    fn from(actor: Option<&'a Actor>) -> Self {
        Self {
            actor,
            rule_name: None,
        }
    }
}
