//! `GET /api/projects/{id}/billing-profiles`

use axum::{Json, extract::State};
use domain::projects::BillingProfile;
use services::billing_profiles;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Lists the billing profiles of a project.
#[utoipa::path(
    get,
    path = "/projects/{id}/billing-profiles",
    tag = "billing_profiles",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Vec<BillingProfile>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_billing_profiles(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<Vec<BillingProfile>>> {
    Ok(Json(
        billing_profiles::list_billing_profiles(&state.ctx, &actor, id).await?,
    ))
}
