//! `DELETE /api/expenses/{id}`

use axum::{extract::State, http::StatusCode};
use services::expenses;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Removes an expense with its files.
#[utoipa::path(
    delete,
    path = "/expenses/{id}",
    tag = "expenses",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn delete_expense(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    expenses::delete_expense(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
