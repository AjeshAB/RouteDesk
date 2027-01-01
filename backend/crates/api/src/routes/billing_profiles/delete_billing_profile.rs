//! `DELETE /api/billing-profiles/{id}`

use axum::{extract::State, http::StatusCode};
use services::billing_profiles;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Removes a billing profile that no location uses.
#[utoipa::path(
    delete,
    path = "/billing-profiles/{id}",
    tag = "billing_profiles",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn delete_billing_profile(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    billing_profiles::delete_billing_profile(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
