//! Turning broken database rules into messages people can act on.

use domain::shared::DomainError;

use crate::ServiceError;

/// Replaces `error` with `explanation` if it was caused by `constraint`.
///
/// The database has the final say on uniqueness. Checking first and writing
/// second would miss two requests that arrive at the same moment.
pub(crate) fn explain_constraint(
    error: sqlx::Error,
    constraint: &str,
    explanation: DomainError,
) -> ServiceError {
    if db::violated_constraint(&error) == Some(constraint) {
        explanation.into()
    } else {
        error.into()
    }
}
