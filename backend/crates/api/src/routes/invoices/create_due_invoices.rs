//! `POST /api/projects/{id}/invoices`

use axum::{Json, extract::State};
use serde::Serialize;
use services::invoices;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// What was made.
#[derive(Serialize, ToSchema)]
pub struct BillingRunResponse {
    /// Ids of the new invoices.
    created: Vec<Uuid>,
    /// What is missing for others.
    problems: Vec<String>,
}

/// Makes the invoices that are due today.
#[utoipa::path(
    post,
    path = "/projects/{id}/invoices",
    tag = "invoices",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = BillingRunResponse), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_due_invoices(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<BillingRunResponse>> {
    let run = invoices::create_due_invoices(&state.ctx, &actor, id).await?;
    Ok(Json(BillingRunResponse {
        created: run.created,
        problems: run.problems,
    }))
}
