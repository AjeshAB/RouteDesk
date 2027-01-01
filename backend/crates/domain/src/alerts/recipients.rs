//! Who is told.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::AlertEventInfo;
use crate::{
    shared::{Validator, tidy_required},
    users::{looks_like_email, normalise_email},
};

/// The people that a rule tells.
///
/// Only staff can be chosen as users or roles. Customers are reached through the
/// contacts of their own project, so nobody hears about somebody else's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(default)]
pub struct AlertRecipients {
    /// Everyone with one of these staff roles.
    pub role_ids: Vec<Uuid>,
    /// These members of staff.
    pub user_ids: Vec<Uuid>,
    /// Contacts of the project, location and link whose purpose has one of these
    /// words in it, such as "billing".
    pub contact_purposes: Vec<String>,
    /// For invoices: the addresses to which the invoice goes.
    pub invoice_emails: bool,
    /// Any other addresses.
    pub emails: Vec<String>,
    /// For tickets: the people who work on it, or the leads of its team while
    /// nobody does.
    pub ticket_assignees: bool,
    /// For tickets: the people who follow it.
    pub ticket_followers: bool,
    /// For tickets: the leads of its team.
    pub ticket_leads: bool,
}

impl AlertRecipients {
    /// Whether nobody was chosen.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Whether somebody was chosen who has no login, and so only gets email.
    fn has_outsiders(&self) -> bool {
        self.invoice_emails || !self.contact_purposes.is_empty() || !self.emails.is_empty()
    }

    /// Cleans the lists and checks the addresses. `field` names the list of
    /// addresses in the form.
    pub(super) fn checked(
        mut self,
        by_email: bool,
        field: &'static str,
        validator: &mut Validator,
    ) -> Self {
        self.contact_purposes = tidy_list(&self.contact_purposes, tidy_required);
        self.emails = tidy_list(&self.emails, normalise_email);
        validator
            .check(
                field,
                self.emails.len() <= 20 && self.emails.iter().all(|email| looks_like_email(email)),
                "Enter up to 20 valid email addresses, with a comma between them.",
            )
            .check(
                field,
                by_email || !self.has_outsiders(),
                "Contacts and other addresses can only get email. Switch email on.",
            );
        self
    }

    /// Takes off what the event cannot use, and keeps internal matters inside:
    /// customers are never told what happens to a ticket by an alert.
    pub(super) fn fit_to(
        mut self,
        event: &AlertEventInfo,
        field: &'static str,
        validator: &mut Validator,
    ) -> Self {
        for choice in [
            &mut self.ticket_assignees,
            &mut self.ticket_followers,
            &mut self.ticket_leads,
        ] {
            *choice &= event.is_about_tickets;
        }
        validator.check(
            field,
            !event.is_about_tickets || self.contact_purposes.is_empty(),
            "Alerts about tickets are for staff. Customers read replies in the ticket.",
        );
        self
    }
}

/// Cleans every entry and leaves out empty and repeated ones.
fn tidy_list(list: &[String], clean: impl Fn(&str) -> String) -> Vec<String> {
    let mut kept = Vec::new();
    for entry in list.iter().map(|entry| clean(entry)) {
        if !entry.is_empty() && !kept.contains(&entry) {
            kept.push(entry);
        }
    }
    kept
}

/// Somebody who can be chosen.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RecipientOption {
    /// Id of the role or user.
    pub id: Uuid,
    /// Its name.
    pub name: String,
}

/// Everybody who can be chosen.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RecipientOptions {
    /// Staff roles.
    pub roles: Vec<RecipientOption>,
    /// Active members of staff.
    pub users: Vec<RecipientOption>,
}
