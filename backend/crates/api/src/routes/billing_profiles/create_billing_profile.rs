//! `POST /api/projects/{id}/billing-profiles`

use axum::{Json, extract::State, http::StatusCode};
use domain::projects::{BillingProfile, BillingProfileInput};
use services::billing_profiles;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Adds a billing profile to a project.
#[utoipa::path(
    post,
    path = "/projects/{id}/billing-profiles",
    tag = "billing_profiles",
    params(("id" = Uuid, Path)),
    request_body = BillingProfileInput,
    responses((status = 201, body = BillingProfile), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_billing_profile(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<BillingProfileInput>,
) -> ApiResult<(StatusCode, Json<BillingProfile>)> {
    let created = billing_profiles::create_billing_profile(&state.ctx, &actor, id, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
