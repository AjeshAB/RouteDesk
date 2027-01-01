//! `PUT /api/billing-profiles/{id}`

use axum::{Json, extract::State};
use domain::projects::{BillingProfile, BillingProfileInput};
use services::billing_profiles;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a billing profile.
#[utoipa::path(
    put,
    path = "/billing-profiles/{id}",
    tag = "billing_profiles",
    params(("id" = Uuid, Path)),
    request_body = BillingProfileInput,
    responses((status = 200, body = BillingProfile), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_billing_profile(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<BillingProfileInput>,
) -> ApiResult<Json<BillingProfile>> {
    Ok(Json(
        billing_profiles::update_billing_profile(&state.ctx, &actor, id, body).await?,
    ))
}
