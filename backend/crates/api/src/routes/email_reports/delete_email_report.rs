//! `DELETE /api/email-reports/{id}`

use axum::{extract::State, http::StatusCode};
use services::email_reports;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Removes a report that goes out by email.
#[utoipa::path(
    delete,
    path = "/email-reports/{id}",
    tag = "email_reports",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn delete_email_report(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    email_reports::delete_email_report(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
