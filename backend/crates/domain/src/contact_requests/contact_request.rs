//! What a visitor writes in the contact form, and the ticket it becomes.

use serde::Deserialize;
use utoipa::ToSchema;

use super::SiteCount;
use crate::{
    shared::{DomainError, Validator, tidy, tidy_required},
    users::{looks_like_email, normalise_email},
};

/// Longest message. Enough for a long enquiry, too short for a pasted document.
const MAX_MESSAGE: usize = 4000;

/// A message sent with the contact form of the public website.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ToSchema)]
pub struct ContactRequestInput {
    /// Who writes.
    pub name: String,
    /// Their company, if they give it.
    #[serde(default)]
    pub company: Option<String>,
    /// Where staff answer.
    pub email: String,
    /// A phone number, if they give it.
    #[serde(default)]
    pub phone: Option<String>,
    /// Roughly how many sites they look after.
    #[serde(default)]
    pub site_count: Option<SiteCount>,
    /// What they want.
    pub message: String,
    /// A field that people never see. Programs that fill in every field fill in
    /// this one too, which gives them away.
    #[serde(default)]
    pub website: Option<String>,
}

impl ContactRequestInput {
    /// Whether a program sent it rather than a person. Such a message is
    /// dropped without a word, so the program learns nothing.
    pub fn is_from_a_program(&self) -> bool {
        self.website
            .as_deref()
            .is_some_and(|text| !text.trim().is_empty())
    }

    /// Cleans and checks the input.
    pub fn checked(self) -> Result<Self, DomainError> {
        let input = Self {
            name: tidy_required(&self.name),
            company: tidy(self.company),
            email: normalise_email(&self.email),
            phone: tidy(self.phone),
            site_count: self.site_count,
            message: tidy_required(&self.message),
            website: None,
        };
        let is_phone = input.phone.as_deref().is_none_or(|phone| {
            phone.chars().any(|c| c.is_ascii_digit())
                && phone
                    .chars()
                    .all(|c| c.is_ascii_digit() || " +-()".contains(c))
        });
        Validator::default()
            .text("name", &input.name, 100)
            .optional_text("company", input.company.as_ref(), 120)
            .check("email", !input.email.is_empty(), "This field is required.")
            .check(
                "email",
                looks_like_email(&input.email) && input.email.len() <= 254,
                "Enter an email address such as name@example.com.",
            )
            .optional_text("phone", input.phone.as_ref(), 30)
            .check(
                "phone",
                is_phone,
                "Use digits, spaces and the signs + - ( ) only.",
            )
            .text("message", &input.message, MAX_MESSAGE)
            .finish()?;
        Ok(input)
    }

    /// The subject of the ticket: who wrote, so staff can tell messages apart.
    pub fn subject(&self) -> String {
        let who = self.company.as_deref().unwrap_or(&self.name);
        format!("Website enquiry from {who}")
    }

    /// The text of the ticket: the message, then everything else they gave.
    pub fn description(&self) -> String {
        let mut lines = vec![self.message.clone(), String::new()];
        lines.push(format!("Name: {}", self.name));
        if let Some(company) = &self.company {
            lines.push(format!("Company: {company}"));
        }
        lines.push(format!("Email: {}", self.email));
        if let Some(phone) = &self.phone {
            lines.push(format!("Phone: {phone}"));
        }
        if let Some(count) = self.site_count {
            lines.push(format!("Sites: {}", count.label()));
        }
        lines.join("\n")
    }

    /// Name and address, as the ticket shows who raised it.
    pub fn sender_label(&self) -> String {
        format!("{} <{}>", self.name, self.email)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled() -> ContactRequestInput {
        ContactRequestInput {
            name: " Priya Nair ".to_owned(),
            company: Some(" Example Retail ".to_owned()),
            email: " Priya@Example.com ".to_owned(),
            phone: Some("+91 90000 00000".to_owned()),
            site_count: Some(SiteCount::UpTo50),
            message: " We have 30 branches. ".to_owned(),
            website: None,
        }
    }

    #[test]
    fn cleans_what_was_typed() {
        let input = filled().checked().unwrap();
        assert_eq!(input.name, "Priya Nair");
        assert_eq!(input.company.as_deref(), Some("Example Retail"));
        assert_eq!(input.email, "priya@example.com");
        assert_eq!(input.message, "We have 30 branches.");
    }

    #[test]
    fn needs_a_name_an_address_and_a_message() {
        let empty = ContactRequestInput {
            name: " ".to_owned(),
            email: "priya".to_owned(),
            message: String::new(),
            ..filled()
        };
        let Err(DomainError::Validation(errors)) = empty.checked() else {
            panic!("should be refused");
        };
        let fields: Vec<&str> = errors.keys().map(|key| key.as_ref()).collect();
        assert_eq!(fields, ["email", "message", "name"]);
    }

    #[test]
    fn refuses_a_phone_number_with_letters() {
        let input = ContactRequestInput {
            phone: Some("call me".to_owned()),
            ..filled()
        };
        let Err(DomainError::Validation(errors)) = input.checked() else {
            panic!("should be refused");
        };
        assert!(errors.contains_key("phone"));
    }

    #[test]
    fn knows_a_program_by_the_hidden_field() {
        assert!(!filled().is_from_a_program());
        let blank = ContactRequestInput {
            website: Some(" ".to_owned()),
            ..filled()
        };
        assert!(!blank.is_from_a_program());
        let filled_in = ContactRequestInput {
            website: Some("https://example.com".to_owned()),
            ..filled()
        };
        assert!(filled_in.is_from_a_program());
    }

    #[test]
    fn writes_a_ticket_for_staff() {
        let input = filled().checked().unwrap();
        assert_eq!(input.subject(), "Website enquiry from Example Retail");
        assert_eq!(
            input.description(),
            "We have 30 branches.\n\nName: Priya Nair\nCompany: Example Retail\n\
             Email: priya@example.com\nPhone: +91 90000 00000\nSites: 11 to 50"
        );
        assert_eq!(input.sender_label(), "Priya Nair <priya@example.com>");
    }

    #[test]
    fn names_the_person_without_a_company() {
        let input = ContactRequestInput {
            company: None,
            phone: None,
            site_count: None,
            ..filled()
        }
        .checked()
        .unwrap();
        assert_eq!(input.subject(), "Website enquiry from Priya Nair");
        assert_eq!(
            input.description(),
            "We have 30 branches.\n\nName: Priya Nair\nEmail: priya@example.com"
        );
    }
}
