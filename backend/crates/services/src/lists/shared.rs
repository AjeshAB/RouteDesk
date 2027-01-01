//! Helpers for the services of lists.

use domain::shared::DomainError;

use crate::{ServiceError, shared::explain_constraint};

/// Explains a failed write when the list already has this name.
pub(super) fn explain_label_taken(error: sqlx::Error) -> ServiceError {
    explain_constraint(
        error,
        "list_options_label_unique",
        DomainError::field("label", "This list already has a choice with this name."),
    )
}
