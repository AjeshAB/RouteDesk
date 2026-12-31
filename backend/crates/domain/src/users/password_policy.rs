//! Rules for passwords that people choose.

use crate::shared::{DomainError, Validator};

/// Length protects better than forced symbols, which people work around.
const MIN_LENGTH: usize = 12;

/// Stops very long input from being used to keep the server busy hashing.
const MAX_LENGTH: usize = 128;

/// Checks a new password against the rules.
pub fn validate_new_password(password: &str, email: &str) -> Result<(), DomainError> {
    let length = password.chars().count();
    let distinct = password
        .chars()
        .collect::<std::collections::HashSet<_>>()
        .len();
    Validator::default()
        .check(
            "new_password",
            length >= MIN_LENGTH,
            "Use at least 12 characters.",
        )
        .check(
            "new_password",
            length <= MAX_LENGTH,
            "Use 128 characters or fewer.",
        )
        .check(
            "new_password",
            distinct >= 5,
            "Use a wider mix of characters.",
        )
        .check(
            "new_password",
            !password.eq_ignore_ascii_case(email),
            "Do not use your email address as the password.",
        )
        .finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_long_passphrases_only() {
        assert!(validate_new_password("green river stone", "a@b.co").is_ok());
        for weak in ["short", "aaaaaaaaaaaaaaaa", "Asha.Nair@example.com"] {
            assert!(
                validate_new_password(weak, "asha.nair@example.com").is_err(),
                "{weak}"
            );
        }
    }
}
