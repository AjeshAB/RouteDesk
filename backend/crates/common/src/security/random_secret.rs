//! Random secrets from the operating system: session tokens and temporary passwords.

use sha2::{Digest, Sha256};

/// 256 bits, far beyond guessing.
const TOKEN_BYTES: usize = 32;

/// Letters and digits that are hard to confuse when read aloud or retyped.
/// Exactly 32 characters, so every random byte maps to one without bias.
const PASSWORD_ALPHABET: &[u8; 32] = b"abcdefghjkmnpqrstuvwxyz23456789A";

/// 16 characters of 5 bits each gives 80 bits.
const TEMPORARY_PASSWORD_LENGTH: usize = 16;

/// A new secret and the hash to store for it.
pub struct SecretToken {
    /// The secret itself. Give it to the browser and never store or log it.
    pub plain: String,
    /// What the database keeps, so a leaked database does not leak sessions.
    pub hash: Vec<u8>,
}

impl SecretToken {
    /// Creates a random token.
    pub fn generate() -> Result<Self, getrandom::Error> {
        let mut bytes = [0u8; TOKEN_BYTES];
        getrandom::fill(&mut bytes)?;
        let plain = hex::encode(bytes);
        let hash = hash_token(&plain);
        Ok(Self { plain, hash })
    }
}

/// Hashes a token for lookup.
///
/// A fast hash is right here: tokens are fully random, so unlike passwords they
/// cannot be guessed from a dictionary.
pub fn hash_token(plain: &str) -> Vec<u8> {
    Sha256::digest(plain.as_bytes()).to_vec()
}

/// Creates a one-time password that an administrator passes on to a user.
pub fn generate_temporary_password() -> Result<String, getrandom::Error> {
    let mut bytes = [0u8; TEMPORARY_PASSWORD_LENGTH];
    getrandom::fill(&mut bytes)?;
    Ok(bytes
        .iter()
        .map(|byte| char::from(PASSWORD_ALPHABET[usize::from(byte % 32)]))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_hash_can_be_recomputed() {
        let token = SecretToken::generate().unwrap();
        assert_eq!(hash_token(&token.plain), token.hash);
    }

    #[test]
    fn temporary_passwords_differ() {
        let first = generate_temporary_password().unwrap();
        assert_eq!(first.len(), TEMPORARY_PASSWORD_LENGTH);
        assert_ne!(first, generate_temporary_password().unwrap());
    }
}
