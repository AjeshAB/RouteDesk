//! `GET /api/invoices/{id}`

use axum::{Json, extract::State};
use domain::invoices::InvoiceDetails;
use services::invoices;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Returns an invoice with its lines and payments.
#[utoipa::path(
    get,
    path = "/invoices/{id}",
    tag = "invoices",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = InvoiceDetails), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_invoice(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<InvoiceDetails>> {
    Ok(Json(invoices::get_invoice(&state.ctx, &actor, id).await?))
}
