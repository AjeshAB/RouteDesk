//! Helpers for the services of tax categories.

use domain::{shared::DomainError, tax::TaxCategory};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{ServiceError, ServiceResult, shared::explain_constraint};

/// Loads a tax category.
pub(super) async fn load_tax_category(
    conn: &mut PgConnection,
    id: Uuid,
) -> ServiceResult<TaxCategory> {
    let found = db::tax_categories::find(conn, id).await?;
    Ok(found.ok_or(DomainError::NotFound("The tax category"))?)
}

/// Explains a failed write when the name is in use.
pub(super) fn explain_name_taken(error: sqlx::Error) -> ServiceError {
    explain_constraint(
        error,
        "tax_categories_name_unique",
        DomainError::field("name", "There is already a tax category with this name."),
    )
}
