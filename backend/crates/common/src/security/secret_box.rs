//! Encryption for secrets that have to be read again, such as Wi-Fi passwords.
//!
//! Login passwords are hashed instead: nobody ever needs to read those back.

use aes_gcm::{
    Aes256Gcm, KeyInit, Nonce,
    aead::{Aead, Payload},
};
use sha2::{Digest, Sha256};

/// AES-GCM's standard nonce length.
const NONCE_BYTES: usize = 12;

/// Encrypting or decrypting failed. Says nothing about the content.
#[derive(Debug, thiserror::Error)]
pub enum SecretBoxError {
    /// The key is not 64 hexadecimal digits.
    #[error("the key must be 64 hexadecimal digits; create one with: openssl rand -hex 32")]
    InvalidKey,
    /// The operating system could not provide random numbers.
    #[error("random source: {0}")]
    Random(getrandom::Error),
    /// The text could not be encrypted.
    #[error("encryption failed")]
    Encrypt,
    /// The data was changed, moved to another record, or encrypted with another key.
    #[error("decryption failed: the data was changed or SECRETS_KEY is a different one")]
    Decrypt,
}

/// Encrypts and decrypts with one key (AES-256-GCM).
#[derive(Clone)]
pub struct SecretBox {
    cipher: Aes256Gcm,
    key_id: String,
}

impl SecretBox {
    /// Creates a box from a key of 64 hexadecimal digits.
    pub fn from_hex(key: &str) -> Result<Self, SecretBoxError> {
        let bytes = hex::decode(key.trim()).map_err(|_| SecretBoxError::InvalidKey)?;
        let cipher = Aes256Gcm::new_from_slice(&bytes).map_err(|_| SecretBoxError::InvalidKey)?;
        // A short fingerprint. It names the key without giving it away.
        let key_id = hex::encode(&Sha256::digest(&bytes)[..4]);
        Ok(Self { cipher, key_id })
    }

    /// Names the key. Stored next to each secret, so keys can be replaced later.
    pub fn key_id(&self) -> &str {
        &self.key_id
    }

    /// Encrypts `plain` for one record.
    ///
    /// `owner` identifies the record. Decrypting needs the same value, so a
    /// secret that is copied to another row in the database cannot be read there.
    pub fn encrypt(&self, plain: &str, owner: &[u8]) -> Result<Vec<u8>, SecretBoxError> {
        let mut nonce = [0u8; NONCE_BYTES];
        getrandom::fill(&mut nonce).map_err(SecretBoxError::Random)?;
        let payload = Payload {
            msg: plain.as_bytes(),
            aad: owner,
        };
        let encrypted = self
            .cipher
            .encrypt(&Nonce::from(nonce), payload)
            .map_err(|_| SecretBoxError::Encrypt)?;
        Ok([nonce.as_slice(), &encrypted].concat())
    }

    /// Encrypts `plain` into letters and digits, which can go in a cookie.
    pub fn seal(&self, plain: &str, owner: &[u8]) -> Result<String, SecretBoxError> {
        Ok(hex::encode(self.encrypt(plain, owner)?))
    }

    /// Decrypts what [`seal`](Self::seal) returned.
    pub fn open(&self, sealed: &str, owner: &[u8]) -> Result<String, SecretBoxError> {
        let stored = hex::decode(sealed).map_err(|_| SecretBoxError::Decrypt)?;
        self.decrypt(&stored, owner)
    }

    /// Decrypts what [`encrypt`](Self::encrypt) returned.
    pub fn decrypt(&self, stored: &[u8], owner: &[u8]) -> Result<String, SecretBoxError> {
        let (nonce, encrypted) = stored
            .split_first_chunk::<NONCE_BYTES>()
            .ok_or(SecretBoxError::Decrypt)?;
        let payload = Payload {
            msg: encrypted,
            aad: owner,
        };
        let plain = self
            .cipher
            .decrypt(&Nonce::from(*nonce), payload)
            .map_err(|_| SecretBoxError::Decrypt)?;
        String::from_utf8(plain).map_err(|_| SecretBoxError::Decrypt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secret_box(digit: &str) -> SecretBox {
        SecretBox::from_hex(&digit.repeat(64)).unwrap()
    }

    #[test]
    fn decrypts_what_it_encrypted() {
        let secrets = secret_box("a");
        let stored = secrets.encrypt("pässword", b"link 1").unwrap();
        assert_eq!(secrets.decrypt(&stored, b"link 1").unwrap(), "pässword");
        // The same text never looks the same twice.
        assert_ne!(stored, secrets.encrypt("pässword", b"link 1").unwrap());
    }

    #[test]
    fn refuses_other_keys_other_records_and_changed_data() {
        let secrets = secret_box("a");
        let mut stored = secrets.encrypt("password", b"link 1").unwrap();
        assert!(secret_box("b").decrypt(&stored, b"link 1").is_err());
        assert!(secrets.decrypt(&stored, b"link 2").is_err());
        stored[20] ^= 1;
        assert!(secrets.decrypt(&stored, b"link 1").is_err());
        assert!(secrets.decrypt(b"short", b"link 1").is_err());
    }

    #[test]
    fn seals_text_for_a_cookie() {
        let secrets = secret_box("a");
        let sealed = secrets.seal("me@example.com", b"device").unwrap();
        assert!(
            sealed
                .chars()
                .all(|character| character.is_ascii_hexdigit())
        );
        assert_eq!(secrets.open(&sealed, b"device").unwrap(), "me@example.com");
        assert!(secrets.open(&sealed, b"other").is_err());
        assert!(secrets.open("not hex", b"device").is_err());
    }

    #[test]
    fn refuses_weak_keys() {
        assert!(SecretBox::from_hex("abc123").is_err());
        assert!(SecretBox::from_hex(&"x".repeat(64)).is_err());
    }
}
