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
    explain_constraints(error, [(constraint, explanation)])
}

/// Like [`explain_constraint`], for a write that several constraints can stop.
pub(crate) fn explain_constraints<const N: usize>(
    error: sqlx::Error,
    explanations: [(&str, DomainError); N],
) -> ServiceError {
    let violated = db::violated_constraint(&error).map(str::to_owned);
    explanations
        .into_iter()
        .find(|(constraint, _)| violated.as_deref() == Some(constraint))
        .map_or_else(|| error.into(), |(_, explanation)| explanation.into())
}
