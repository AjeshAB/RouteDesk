//! Password hashing that does not hold up other requests.

use std::sync::LazyLock;

use common::security;

use crate::{ServiceError, ServiceResult};

/// Compared against when an email is unknown, so that the answer takes as long
/// as for a known one and does not reveal which emails have accounts.
static DUMMY_HASH: LazyLock<Option<String>> =
    LazyLock::new(|| security::hash_password("no account has this password").ok());

/// Hashes a password on a thread meant for slow work.
pub(crate) async fn hash(password: String) -> ServiceResult<String> {
    let hash = tokio::task::spawn_blocking(move || security::hash_password(&password))
        .await
        .map_err(|error| ServiceError::Internal(error.to_string()))??;
    Ok(hash)
}

/// Checks a password on a thread meant for slow work.
///
/// Pass `None` when there is no account: the check then takes the same time and
/// always fails.
pub(crate) async fn verify(password: String, stored: Option<String>) -> ServiceResult<bool> {
    let is_correct = tokio::task::spawn_blocking(move || match stored {
        Some(hash) => security::verify_password(&password, &hash),
        None => {
            if let Some(hash) = DUMMY_HASH.as_deref() {
                let _ = security::verify_password(&password, hash);
            }
            Ok(false)
        }
    })
    .await
    .map_err(|error| ServiceError::Internal(error.to_string()))??;
    Ok(is_correct)
}
