//! The error type of all services.

use common::security::{AuthenticatorKeyError, PasswordHashError, SecretBoxError};
use documents::DocumentError;
use domain::shared::DomainError;
use integrations::{files::FileStoreError, ping::PingError};

/// Result of a service.
pub type ServiceResult<T> = Result<T, ServiceError>;

/// Why a service failed.
#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    /// The request was refused. The message is safe to show.
    #[error(transparent)]
    Domain(#[from] DomainError),
    /// Something broke. The details are for the log only.
    #[error("internal error: {0}")]
    Internal(String),
}

impl From<sqlx::Error> for ServiceError {
    fn from(error: sqlx::Error) -> Self {
        Self::Internal(format!("database: {error}"))
    }
}

impl From<PasswordHashError> for ServiceError {
    fn from(error: PasswordHashError) -> Self {
        Self::Internal(error.to_string())
    }
}

impl From<SecretBoxError> for ServiceError {
    fn from(error: SecretBoxError) -> Self {
        Self::Internal(error.to_string())
    }
}

impl From<AuthenticatorKeyError> for ServiceError {
    fn from(error: AuthenticatorKeyError) -> Self {
        Self::Internal(error.to_string())
    }
}

impl From<DocumentError> for ServiceError {
    fn from(error: DocumentError) -> Self {
        Self::Internal(format!("document: {error}"))
    }
}

impl From<FileStoreError> for ServiceError {
    fn from(error: FileStoreError) -> Self {
        Self::Internal(error.to_string())
    }
}

impl From<PingError> for ServiceError {
    fn from(error: PingError) -> Self {
        Self::Internal(error.to_string())
    }
}

impl ServiceError {
    /// Wraps a failure of the operating system's random source.
    pub(crate) fn random(error: impl std::fmt::Display) -> Self {
        Self::Internal(format!("random source: {error}"))
    }
}
