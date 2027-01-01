//! `DELETE /api/invoices/{id}`

use axum::{extract::State, http::StatusCode};
use services::invoices;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Throws a draft away. What was on it is due again.
#[utoipa::path(
    delete,
    path = "/invoices/{id}",
    tag = "invoices",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn delete_draft(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    invoices::delete_draft(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
