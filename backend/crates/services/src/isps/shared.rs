//! Helpers for the services of ISPs.

use domain::{isps::Isp, shared::DomainError};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{ServiceError, ServiceResult, shared::explain_constraint};

/// Loads an ISP.
pub(crate) async fn load_isp(conn: &mut PgConnection, id: Uuid) -> ServiceResult<Isp> {
    let found = db::isps::find(conn, id).await?;
    Ok(found.ok_or(DomainError::NotFound("The ISP"))?)
}

/// Explains a failed write when the name is in use.
pub(super) fn explain_name_taken(error: sqlx::Error) -> ServiceError {
    explain_constraint(
        error,
        "isps_name_unique",
        DomainError::field("name", "Another ISP already has this name."),
    )
}
