//! The secret that an authenticator app shares with RouteDesk (TOTP, RFC 6238).
//!
//! The app and the server both turn the secret and the current time into a
//! six-digit code that changes every 30 seconds. The settings here are the ones
//! that every common app understands: SHA-1, six digits, 30 seconds.

use totp_rs::{Algorithm, Secret, TOTP};

/// 160 bits, the length that RFC 4226 recommends.
const SECRET_BYTES: usize = 20;

/// Seconds that one code lasts.
const STEP_SECONDS: u64 = 30;

/// Digits in a code.
const DIGITS: usize = 6;

/// Name shown in the app next to the account.
const ISSUER: &str = "RouteDesk";

/// Setting up a key failed. Says nothing about the secret.
#[derive(Debug, thiserror::Error)]
pub enum AuthenticatorKeyError {
    /// The operating system could not provide random numbers.
    #[error("random source: {0}")]
    Random(getrandom::Error),
    /// The stored secret does not have the right form.
    #[error("the stored authenticator secret is not valid")]
    Invalid,
}

/// One person's shared secret, ready to check codes with.
pub struct AuthenticatorKey {
    totp: TOTP,
}

impl AuthenticatorKey {
    /// Creates a new random secret for the account `email`.
    pub fn generate(email: &str) -> Result<Self, AuthenticatorKeyError> {
        let mut secret = vec![0u8; SECRET_BYTES];
        getrandom::fill(&mut secret).map_err(AuthenticatorKeyError::Random)?;
        Self::from_bytes(secret, email)
    }

    /// Rebuilds a key from the stored secret.
    pub fn from_bytes(secret: Vec<u8>, email: &str) -> Result<Self, AuthenticatorKeyError> {
        // An issuer or account with a colon would break the address for apps.
        let account = email.replace(':', "");
        TOTP::new(
            Algorithm::SHA1,
            DIGITS,
            0,
            STEP_SECONDS,
            secret,
            Some(ISSUER.to_owned()),
            account,
        )
        .map(|totp| Self { totp })
        .map_err(|_| AuthenticatorKeyError::Invalid)
    }

    /// Rebuilds a key from what [`to_stored`](Self::to_stored) gave.
    pub fn from_stored(stored: &str, email: &str) -> Result<Self, AuthenticatorKeyError> {
        let secret = hex::decode(stored).map_err(|_| AuthenticatorKeyError::Invalid)?;
        Self::from_bytes(secret, email)
    }

    /// Rebuilds a key from the letters that [`secret_text`](Self::secret_text)
    /// gave, as an app does when they are typed in.
    pub fn from_secret_text(text: &str, email: &str) -> Result<Self, AuthenticatorKeyError> {
        let secret = Secret::Encoded(text.to_owned())
            .to_bytes()
            .map_err(|_| AuthenticatorKeyError::Invalid)?;
        Self::from_bytes(secret, email)
    }

    /// The secret as text, to encrypt and store.
    pub fn to_stored(&self) -> String {
        hex::encode(&self.totp.secret)
    }

    /// The raw secret.
    pub fn secret(&self) -> &[u8] {
        &self.totp.secret
    }

    /// The secret in the letters that people type into an app by hand.
    pub fn secret_text(&self) -> String {
        self.totp.get_secret_base32()
    }

    /// The `otpauth://` address that a QR code carries.
    pub fn setup_address(&self) -> String {
        self.totp.get_url()
    }

    /// The 30-second step that `unix_seconds` falls in.
    pub fn step_at(unix_seconds: u64) -> u64 {
        unix_seconds / STEP_SECONDS
    }

    /// Finds the step whose code is `code`, allowing one step either side for
    /// clocks that are a little off. Returns `None` for a wrong code.
    pub fn matching_step(&self, code: &str, unix_seconds: u64) -> Option<u64> {
        let now = Self::step_at(unix_seconds);
        // Every step is compared, so the time taken does not tell which matched.
        let mut found = None;
        for step in now.saturating_sub(1)..=now + 1 {
            let expected = self.totp.generate(step * STEP_SECONDS);
            if same_text(expected.as_bytes(), code.as_bytes()) {
                found = Some(step);
            }
        }
        found
    }

    /// The code for a moment, for tests and for the demo.
    pub fn code_at(&self, unix_seconds: u64) -> String {
        self.totp.generate(unix_seconds)
    }
}

/// Compares two codes in a time that does not depend on where they differ.
fn same_text(left: &[u8], right: &[u8]) -> bool {
    left.len() == right.len()
        && left
            .iter()
            .zip(right)
            .fold(0u8, |difference, (a, b)| difference | (a ^ b))
            == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The SHA-1 secret of RFC 6238's test vectors.
    fn rfc_key() -> AuthenticatorKey {
        AuthenticatorKey::from_bytes(b"12345678901234567890".to_vec(), "asha@example.com").unwrap()
    }

    #[test]
    fn gives_the_codes_of_the_standard() {
        // RFC 6238, appendix B, with the last six of the eight digits.
        assert_eq!(rfc_key().code_at(59), "287082");
        assert_eq!(rfc_key().code_at(1_111_111_109), "081804");
    }

    #[test]
    fn accepts_one_step_either_side_and_no_more() {
        let key = rfc_key();
        let now = 1_111_111_109;
        let code = key.code_at(now);
        let step = AuthenticatorKey::step_at(now);
        assert_eq!(key.matching_step(&code, now), Some(step));
        assert_eq!(key.matching_step(&code, now + 30), Some(step));
        assert_eq!(key.matching_step(&code, now - 30), Some(step));
        assert_eq!(key.matching_step(&code, now + 90), None);
        assert_eq!(key.matching_step("000000", now), None);
        assert_eq!(key.matching_step("12345", now), None);
    }

    #[test]
    fn new_keys_differ_and_fit_the_apps() {
        let key = AuthenticatorKey::generate("asha@example.com").unwrap();
        assert_eq!(key.secret().len(), SECRET_BYTES);
        assert_ne!(
            key.secret(),
            AuthenticatorKey::generate("asha@example.com")
                .unwrap()
                .secret()
        );
        let address = key.setup_address();
        assert!(address.starts_with("otpauth://totp/RouteDesk:asha%40example.com?"));
        assert!(address.contains(&format!("secret={}", key.secret_text())));
        assert!(address.contains("issuer=RouteDesk"));
    }

    #[test]
    fn survives_being_stored() {
        let key = AuthenticatorKey::generate("asha@example.com").unwrap();
        let again = AuthenticatorKey::from_stored(&key.to_stored(), "asha@example.com").unwrap();
        assert_eq!(key.secret(), again.secret());
        assert!(AuthenticatorKey::from_stored("not hex", "asha@example.com").is_err());
        let typed =
            AuthenticatorKey::from_secret_text(&key.secret_text(), "asha@example.com").unwrap();
        assert_eq!(key.secret(), typed.secret());
    }

    #[test]
    fn refuses_a_secret_that_is_too_short() {
        assert!(AuthenticatorKey::from_bytes(vec![1; 8], "asha@example.com").is_err());
    }
}
