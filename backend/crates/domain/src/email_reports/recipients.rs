//! Who gets a report.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    alerts::AlertRecipients,
    shared::{Validator, tidy_list},
    users::{looks_like_email, normalise_email},
};

/// The people who get a report. Reports cover all customers, so they are for staff.
/// Other addresses are for a mailbox of the company or its accountant.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(default)]
pub struct ReportRecipients {
    /// Everyone with one of these staff roles.
    pub role_ids: Vec<Uuid>,
    /// These members of staff.
    pub user_ids: Vec<Uuid>,
    /// Any other addresses.
    pub emails: Vec<String>,
}

impl ReportRecipients {
    /// Whether nobody was chosen.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Cleans and checks the addresses.
    pub(super) fn checked(mut self, validator: &mut Validator) -> Self {
        self.emails = tidy_list(&self.emails, normalise_email);
        validator.check(
            "emails",
            self.emails.len() <= 20 && self.emails.iter().all(|email| looks_like_email(email)),
            "Enter up to 20 valid email addresses, with a comma between them.",
        );
        self
    }
}

/// Staff are found in the same way as for an alert.
impl From<&ReportRecipients> for AlertRecipients {
    fn from(recipients: &ReportRecipients) -> Self {
        Self {
            role_ids: recipients.role_ids.clone(),
            user_ids: recipients.user_ids.clone(),
            ..Self::default()
        }
    }
}
