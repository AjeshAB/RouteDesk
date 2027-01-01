//! `POST /api/invoices/{id}/issue`

use axum::{Json, extract::State};
use domain::invoices::InvoiceDetails;
use services::invoices;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Gives a draft its number. It cannot be changed afterwards.
#[utoipa::path(
    post,
    path = "/invoices/{id}/issue",
    tag = "invoices",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = InvoiceDetails), (status = "4XX", body = ErrorBody)),
)]
pub async fn issue_invoice(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<InvoiceDetails>> {
    Ok(Json(invoices::issue_invoice(&state.ctx, &actor, id).await?))
}
