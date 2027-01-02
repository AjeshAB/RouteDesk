//! The one error type that rules and use cases return.

use super::FieldErrors;

/// A request that cannot be carried out, in terms the user can act on.
///
/// Messages are shown to people, so they must be plain and must not contain
/// internal details.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DomainError {
    /// Email or password is wrong. Deliberately does not say which.
    #[error("The email or password is not correct.")]
    InvalidCredentials,
    /// The password was right but the account is switched off.
    #[error("This account is deactivated. Please contact your administrator.")]
    AccountDeactivated,
    /// Too many failed logins in a short time.
    #[error("Too many failed attempts. Please try again in 15 minutes.")]
    TooManyAttempts,
    /// There is no valid session.
    #[error("Please log in to continue.")]
    NotSignedIn,
    /// The user has to choose their own password first.
    #[error("Please choose a new password to continue.")]
    PasswordChangeRequired,
    /// A role of the user needs two-step sign-in, which they have not set up.
    #[error("Please set up two-step sign-in to continue.")]
    TwoFactorSetupRequired,
    /// The password was right too long ago, or the login was started elsewhere.
    #[error("The login took too long. Please enter your email and password again.")]
    LoginExpired,
    /// The person is signed in but may not do this.
    #[error("{0}")]
    Forbidden(String),
    /// The record does not exist.
    #[error("{0} was not found.")]
    NotFound(&'static str),
    /// The request clashes with the current state of the data.
    #[error("{0}")]
    Conflict(String),
    /// One or more fields are not valid.
    #[error("Please check the highlighted fields.")]
    Validation(FieldErrors),
}

impl DomainError {
    /// Shorthand for a validation error on a single field.
    pub fn field(name: &'static str, message: impl Into<String>) -> Self {
        Self::Validation(FieldErrors::from([(name.into(), message.into())]))
    }
}
