//! Email addresses as login names.

/// Brings an email into the one form that is stored and compared, so
/// `Asha@Example.com ` and `asha@example.com` are the same login.
pub fn normalise_email(raw: &str) -> String {
    raw.trim().to_lowercase()
}

/// A light check that catches typing mistakes. Only a message that arrives can
/// prove an address is real, so this does not try to be exhaustive.
pub(crate) fn looks_like_email(email: &str) -> bool {
    let Some((name, host)) = email.split_once('@') else {
        return false;
    };
    !name.is_empty()
        && !host.contains('@')
        && host.contains('.')
        && !host.starts_with('.')
        && !host.ends_with('.')
        && !email.chars().any(|c| c.is_whitespace() || c.is_control())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalises_case_and_spaces() {
        assert_eq!(normalise_email(" Asha@Example.COM "), "asha@example.com");
    }

    #[test]
    fn spots_typing_mistakes() {
        assert!(looks_like_email("asha@example.com"));
        for wrong in [
            "asha",
            "@example.com",
            "asha@example",
            "a b@example.com",
            "a@b@c.com",
        ] {
            assert!(!looks_like_email(wrong), "{wrong}");
        }
    }
}
