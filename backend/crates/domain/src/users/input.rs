//! What an administrator enters for a user.

use uuid::Uuid;

use super::email::{looks_like_email, normalise_email};
use crate::shared::{DomainError, Validator};

/// Details for a new or changed user, cleaned and checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserInput {
    /// Login name, normalised.
    pub email: String,
    /// Name shown in the product.
    pub full_name: String,
    /// Whether the person can log in.
    pub is_active: bool,
    /// Roles to hold, without duplicates.
    pub role_ids: Vec<Uuid>,
    /// Projects a customer login can see, without duplicates.
    pub project_ids: Vec<Uuid>,
}

impl UserInput {
    /// Cleans and checks raw input.
    pub fn new(
        email: &str,
        full_name: &str,
        is_active: bool,
        mut role_ids: Vec<Uuid>,
        mut project_ids: Vec<Uuid>,
    ) -> Result<Self, DomainError> {
        let email = normalise_email(email);
        role_ids.sort_unstable();
        role_ids.dedup();
        project_ids.sort_unstable();
        project_ids.dedup();

        Validator::default()
            .text("email", &email, 254)
            .check(
                "email",
                looks_like_email(&email),
                "Enter a valid email address.",
            )
            .text("full_name", full_name, 120)
            // Without a role there is no portal to send the person to.
            .check(
                "role_ids",
                !role_ids.is_empty(),
                "Choose at least one role.",
            )
            .finish()?;

        Ok(Self {
            email,
            full_name: full_name.trim().to_owned(),
            is_active,
            role_ids,
            project_ids,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_every_problem_at_once() {
        let error = UserInput::new("nope", " ", true, vec![], vec![]).unwrap_err();
        let DomainError::Validation(fields) = error else {
            panic!("expected a validation error");
        };
        assert_eq!(
            fields.keys().copied().collect::<Vec<_>>(),
            ["email", "full_name", "role_ids"]
        );
    }

    #[test]
    fn cleans_valid_input() {
        let role = Uuid::nil();
        let input = UserInput::new(" A@B.co ", " Asha ", true, vec![role, role], vec![]).unwrap();
        assert_eq!(
            (input.email.as_str(), input.full_name.as_str()),
            ("a@b.co", "Asha")
        );
        assert_eq!(input.role_ids, [role]);
    }
}
