//! People to call about a project, a location, an ISP or one link.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    shared::{DomainError, Validator, tidy, tidy_required},
    users::looks_like_email,
};

/// Kind of record a contact belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ContactOwnerKind {
    /// A project.
    Project,
    /// A location.
    Location,
    /// An ISP.
    Isp,
    /// A link.
    Link,
}

/// The record a contact belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ContactOwner {
    /// Kind of record.
    pub kind: ContactOwnerKind,
    /// Its id.
    pub id: Uuid,
}

impl ContactOwner {
    /// The id if the owner is of the given kind. Each kind has its own column.
    pub fn id_if(self, kind: ContactOwnerKind) -> Option<Uuid> {
        (self.kind == kind).then_some(self.id)
    }
}

/// A person to call.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Contact {
    /// Contact id.
    pub id: Uuid,
    /// Name.
    pub name: String,
    /// What to call them about, such as billing or escalation level 2.
    pub purpose: Option<String>,
    /// Job title.
    pub job_title: Option<String>,
    /// Phone number.
    pub phone: Option<String>,
    /// WhatsApp number.
    pub whatsapp: Option<String>,
    /// Email address.
    pub email: Option<String>,
    /// When they can be reached.
    pub available: Option<String>,
    /// Internal notes. Never shown to customers.
    pub notes: Option<String>,
}

/// What a person enters for a contact. Only the name is required.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ContactInput {
    /// Name.
    pub name: String,
    /// What to call them about.
    pub purpose: Option<String>,
    /// Job title.
    pub job_title: Option<String>,
    /// Phone number.
    pub phone: Option<String>,
    /// WhatsApp number.
    pub whatsapp: Option<String>,
    /// Email address.
    pub email: Option<String>,
    /// When they can be reached.
    pub available: Option<String>,
    /// Internal notes.
    pub notes: Option<String>,
}

impl ContactInput {
    /// Cleans and checks the input.
    pub fn checked(self) -> Result<Self, DomainError> {
        let input = Self {
            name: tidy_required(&self.name),
            purpose: tidy(self.purpose),
            job_title: tidy(self.job_title),
            phone: tidy(self.phone),
            whatsapp: tidy(self.whatsapp),
            email: tidy(self.email),
            available: tidy(self.available),
            notes: tidy(self.notes),
        };
        Validator::default()
            .text("name", &input.name, 120)
            .optional_text("purpose", input.purpose.as_ref(), 120)
            .optional_text("job_title", input.job_title.as_ref(), 120)
            .check(
                "phone",
                input.phone.as_deref().is_none_or(looks_like_phone),
                "Enter a valid phone number.",
            )
            .check(
                "whatsapp",
                input.whatsapp.as_deref().is_none_or(looks_like_phone),
                "Enter a valid phone number.",
            )
            .check(
                "email",
                input.email.as_deref().is_none_or(looks_like_email),
                "Enter a valid email address.",
            )
            .optional_text("available", input.available.as_ref(), 120)
            .optional_text("notes", input.notes.as_ref(), 1000)
            .finish()?;
        Ok(input)
    }
}

/// A light check that catches typing mistakes. Short numbers such as 198 and
/// extensions are fine.
fn looks_like_phone(number: &str) -> bool {
    number.len() <= 40
        && number.chars().filter(char::is_ascii_digit).count() >= 3
        && number
            .chars()
            .all(|c| c.is_ascii_digit() || " +-().,/extEXT".contains(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_the_ways_people_write_phone_numbers() {
        for number in ["+91 98470 12345", "0484-2345678 ext 12", "198"] {
            assert!(looks_like_phone(number), "{number}");
        }
        for wrong in ["call me", "12", "98470 o1234"] {
            assert!(!looks_like_phone(wrong), "{wrong}");
        }
    }
}
