//! Reading what somebody typed as a code.

use crate::shared::DomainError;

/// Digits in a code from an app.
const APP_CODE_DIGITS: usize = 6;

/// Characters in a backup code, without the dashes that group them.
const BACKUP_CODE_CHARACTERS: usize = 12;

/// A code as typed at sign-in, cleaned of spaces and dashes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignInCode {
    /// Six digits from the authenticator app.
    App(String),
    /// One of the one-time backup codes, in capitals.
    Backup(String),
}

impl SignInCode {
    /// Reads a typed code. Spaces, dashes and small letters are all right, and
    /// so are the letters I, L and O for the digits 1 and 0 in a backup code.
    pub fn parse(typed: &str) -> Result<Self, DomainError> {
        let cleaned: String = typed
            .chars()
            .filter(|character| !character.is_whitespace() && *character != '-')
            .collect();
        if cleaned.len() == APP_CODE_DIGITS && cleaned.chars().all(|c| c.is_ascii_digit()) {
            return Ok(Self::App(cleaned));
        }
        let backup: String = cleaned
            .chars()
            .map(|character| match character.to_ascii_uppercase() {
                'I' | 'L' => '1',
                'O' => '0',
                other => other,
            })
            .collect();
        if backup.chars().count() == BACKUP_CODE_CHARACTERS
            && backup.chars().all(|c| c.is_ascii_alphanumeric())
        {
            return Ok(Self::Backup(backup));
        }
        Err(DomainError::field(
            "code",
            "Enter the 6-digit code from your app, or one of your backup codes.",
        ))
    }

    /// Reads a code that must come from the app, such as the first one while
    /// setting it up.
    pub fn parse_app_code(typed: &str) -> Result<String, DomainError> {
        match Self::parse(typed) {
            Ok(Self::App(code)) => Ok(code),
            _ => Err(DomainError::field(
                "code",
                "Enter the 6-digit code that your app shows.",
            )),
        }
    }
}

/// Groups a backup code in fours, such as `7KQ2-M9XD-4TRA`, to read it easily.
pub fn format_backup_code(code: &str) -> String {
    code.chars()
        .collect::<Vec<_>>()
        .chunks(4)
        .map(|group| group.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_app_codes_with_spaces() {
        assert_eq!(
            SignInCode::parse(" 123 456 "),
            Ok(SignInCode::App("123456".to_owned()))
        );
        assert_eq!(
            SignInCode::parse_app_code("123456"),
            Ok("123456".to_owned())
        );
    }

    #[test]
    fn reads_backup_codes_forgivingly() {
        let expected = Ok(SignInCode::Backup("7KQ2M9XD4T10".to_owned()));
        assert_eq!(SignInCode::parse("7KQ2-M9XD-4T10"), expected);
        assert_eq!(SignInCode::parse("7kq2 m9xd 4tlo"), expected);
        assert!(SignInCode::parse_app_code("7KQ2-M9XD-4T10").is_err());
    }

    #[test]
    fn refuses_anything_else() {
        for typed in ["", "12345", "1234567", "abc", "7KQ2-M9XD-4T1", "12345!"] {
            assert!(SignInCode::parse(typed).is_err(), "{typed}");
        }
    }

    #[test]
    fn groups_backup_codes_in_fours() {
        assert_eq!(format_backup_code("7KQ2M9XD4TRA"), "7KQ2-M9XD-4TRA");
    }
}
