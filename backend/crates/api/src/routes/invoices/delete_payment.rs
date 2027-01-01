//! `DELETE /api/payments/{id}`

use axum::{extract::State, http::StatusCode};
use services::invoices;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Removes a payment that was entered by mistake.
#[utoipa::path(
    delete,
    path = "/payments/{id}",
    tag = "invoices",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn delete_payment(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    invoices::delete_payment(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
