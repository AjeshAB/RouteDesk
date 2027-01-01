//! Who changes a record.

use db::ticket_entries::EntryAuthor;
use domain::access::Actor;

/// Who changes a record: a person, a rule that a person set up, or RouteDesk
/// itself. Converts from an [`Actor`], so that services can pass theirs on.
#[derive(Clone, Copy, Default)]
pub(crate) struct Author<'a> {
    /// The person, if they have a login.
    pub actor: Option<&'a Actor>,
    /// Name of the ticket rule.
    pub rule_name: Option<&'a str>,
    /// Name and address of somebody who writes by email.
    pub sender: Option<&'a str>,
}

impl<'a> Author<'a> {
    /// RouteDesk itself.
    pub const ROUTEDESK: Self = Self {
        actor: None,
        rule_name: None,
        sender: None,
    };

    /// A ticket rule.
    pub fn rule(name: &'a str) -> Self {
        Self {
            rule_name: Some(name),
            ..Self::ROUTEDESK
        }
    }

    /// Somebody who writes by email, with or without a login.
    pub fn by_email(actor: Option<&'a Actor>, sender: &'a str) -> Self {
        Self {
            actor,
            sender: Some(sender),
            ..Self::ROUTEDESK
        }
    }

    /// Whether it is a person, as opposed to a program.
    pub fn is_person(self) -> bool {
        self.actor.is_some() || self.sender.is_some()
    }

    /// The same as the author of an entry in a timeline. Somebody without a login
    /// counts as a customer.
    pub fn of_entry(self) -> EntryAuthor<'a> {
        EntryAuthor {
            user_id: self.actor.map(|actor| actor.user_id),
            rule_name: self.rule_name,
            sender: self.sender,
            is_customer: match self.actor {
                Some(actor) => actor.is_customer(),
                None => self.sender.is_some(),
            },
        }
    }
}

impl<'a> From<&'a Actor> for Author<'a> {
    fn from(actor: &'a Actor) -> Self {
        Self::from(Some(actor))
    }
}

impl<'a> From<Option<&'a Actor>> for Author<'a> {
    fn from(actor: Option<&'a Actor>) -> Self {
        Self {
            actor,
            ..Self::ROUTEDESK
        }
    }
}
