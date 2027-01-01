//! Helpers for the services of saved replies.

use domain::{saved_replies::SavedReply, shared::DomainError};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{ServiceError, ServiceResult, shared::explain_constraint};

/// Loads one saved reply.
pub(super) async fn load_saved_reply(
    conn: &mut PgConnection,
    id: Uuid,
) -> ServiceResult<SavedReply> {
    let found = db::saved_replies::list(conn).await?;
    let found = found.into_iter().find(|item| item.id == id);
    Ok(found.ok_or(DomainError::NotFound("The saved reply"))?)
}

/// Explains a failed write when there is such a saved reply already.
pub(super) fn explain_taken(error: sqlx::Error) -> ServiceError {
    explain_constraint(
        error,
        "saved_replies_name_unique",
        DomainError::field("name", "This name is in use already."),
    )
}
