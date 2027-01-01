//! `POST /api/invoices/{id}/payments`

use axum::{Json, extract::State, http::StatusCode};
use domain::invoices::{InvoiceDetails, PaymentInput};
use services::invoices;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Records a payment. Returns the invoice with it.
#[utoipa::path(
    post,
    path = "/invoices/{id}/payments",
    tag = "invoices",
    params(("id" = Uuid, Path)),
    request_body = PaymentInput,
    responses((status = 201, body = InvoiceDetails), (status = "4XX", body = ErrorBody)),
)]
pub async fn add_payment(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<PaymentInput>,
) -> ApiResult<(StatusCode, Json<InvoiceDetails>)> {
    let created = invoices::add_payment(&state.ctx, &actor, id, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
