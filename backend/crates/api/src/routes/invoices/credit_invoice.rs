//! `POST /api/invoices/{id}/credit-notes`

use axum::{Json, extract::State, http::StatusCode};
use domain::invoices::{CreditInput, InvoiceDetails};
use services::invoices;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Takes back an invoice or a part of it. Returns the credit note.
#[utoipa::path(
    post,
    path = "/invoices/{id}/credit-notes",
    tag = "invoices",
    params(("id" = Uuid, Path)),
    request_body = CreditInput,
    responses((status = 201, body = InvoiceDetails), (status = "4XX", body = ErrorBody)),
)]
pub async fn credit_invoice(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<CreditInput>,
) -> ApiResult<(StatusCode, Json<InvoiceDetails>)> {
    let created = invoices::credit_invoice(&state.ctx, &actor, id, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
