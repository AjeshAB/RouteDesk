//! One-time backup codes for two-step sign-in, for when the phone is not at hand.
//!
//! A code is 12 characters of Crockford's base 32: digits and capitals without
//! I, L, O and U, so nothing is mistaken for something else. That is 60 random
//! bits, far beyond guessing within the limit on wrong codes. Only a hash is
//! stored, mixed with the person's id, so a leaked database gives nothing away
//! and the same code of two people looks different.

use sha2::{Digest, Sha256};

/// The characters of a code. Exactly 32, so each random byte maps to one
/// without bias.
pub const BACKUP_CODE_ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// Characters in a code.
pub const BACKUP_CODE_LENGTH: usize = 12;

/// Creates `count` new codes, in the plain form that [`hash_backup_code`] takes.
pub fn generate_backup_codes(count: usize) -> Result<Vec<String>, getrandom::Error> {
    (0..count)
        .map(|_| {
            let mut bytes = [0u8; BACKUP_CODE_LENGTH];
            getrandom::fill(&mut bytes)?;
            Ok(bytes
                .iter()
                .map(|byte| char::from(BACKUP_CODE_ALPHABET[usize::from(byte % 32)]))
                .collect())
        })
        .collect()
}

/// What the database keeps for one person's code.
///
/// A fast hash is right here, as for session tokens: the codes are random, so
/// they cannot be found in a dictionary.
pub fn hash_backup_code(owner: &[u8], code: &str) -> Vec<u8> {
    let mut hasher = Sha256::new();
    hasher.update(owner);
    hasher.update(b":");
    hasher.update(code.as_bytes());
    hasher.finalize().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_have_the_right_form_and_differ() {
        let codes = generate_backup_codes(10).unwrap();
        assert_eq!(codes.len(), 10);
        for code in &codes {
            assert_eq!(code.len(), BACKUP_CODE_LENGTH);
            assert!(
                code.bytes()
                    .all(|byte| BACKUP_CODE_ALPHABET.contains(&byte))
            );
        }
        let mut unique = codes.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), codes.len());
    }

    #[test]
    fn the_same_code_of_two_people_hashes_differently() {
        let code = "ABCD1234EFGH";
        assert_eq!(
            hash_backup_code(b"one", code),
            hash_backup_code(b"one", code)
        );
        assert_ne!(
            hash_backup_code(b"one", code),
            hash_backup_code(b"two", code)
        );
    }
}
