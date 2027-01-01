//! Logins for the made-up people.

/// Email of the made-up Admin, who also appears as the author of every demo
/// record.
pub const DEMO_ADMIN_EMAIL: &str = "demo-admin@example.com";

/// Password of every made-up login. It is public, so demo data must never be
/// added to a live site.
pub const DEMO_PASSWORD: &str = "routedesk-demo-login";

/// Invented first and last names, combined into people.
const FIRST_NAMES: [&str; 12] = [
    "Anu", "Rahul", "Meera", "Arjun", "Fathima", "Joel", "Lakshmi", "Nikhil", "Sneha", "Vivek",
    "Divya", "Sameer",
];
const LAST_NAMES: [&str; 7] = [
    "Demo",
    "Sample",
    "Example",
    "Testwell",
    "Placeholder",
    "Mockridge",
    "Trialson",
];

/// A made-up full name. Different numbers give different names.
pub fn demo_name(number: usize) -> String {
    let first = FIRST_NAMES[number % FIRST_NAMES.len()];
    let last = LAST_NAMES[(number / FIRST_NAMES.len() + number) % LAST_NAMES.len()];
    format!("{first} {last}")
}

/// Email of the made-up staff member who holds a role, such as
/// `network-lead@example.com`. A number tells several holders of one role apart.
pub fn staff_email(role_name: &str, number: Option<usize>) -> String {
    let slug = slug(role_name);
    match number {
        Some(number) => format!("{slug}-{number}@example.com"),
        None => format!("{slug}@example.com"),
    }
}

/// Email of the made-up customer login of a project.
pub fn customer_email(project_name: &str) -> String {
    format!("customer.{}@example.com", slug(project_name))
}

/// Lower case letters and digits, with dashes between words.
fn slug(text: &str) -> String {
    text.split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::users::{UserInput, validate_new_password};

    #[test]
    fn staff_emails_follow_the_role() {
        assert_eq!(
            staff_email("Network lead", None),
            "network-lead@example.com"
        );
        assert_eq!(
            staff_email("Accounts employee", Some(2)),
            "accounts-employee-2@example.com"
        );
    }

    #[test]
    fn customer_emails_follow_the_project() {
        assert_eq!(
            customer_email("Kayal Retail"),
            "customer.kayal-retail@example.com"
        );
    }

    #[test]
    fn demo_logins_pass_the_usual_checks() {
        assert!(validate_new_password(DEMO_PASSWORD, DEMO_ADMIN_EMAIL).is_ok());
        let email = staff_email("Delivery employee", Some(1));
        assert!(
            UserInput::new(
                &email,
                &demo_name(5),
                true,
                vec![uuid::Uuid::nil()],
                vec![],
                vec![]
            )
            .is_ok()
        );
    }

    #[test]
    fn names_vary() {
        assert_ne!(demo_name(0), demo_name(1));
        assert_ne!(demo_name(0), demo_name(12));
    }
}
