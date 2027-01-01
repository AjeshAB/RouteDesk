//! `POST /api/customer-tickets/{id}/replies`

use axum::{Json, extract::State, http::StatusCode};
use domain::tickets::{CustomerReplyInput, CustomerTicket};
use services::customer_tickets;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Answers in a ticket as its customer. Opens a ticket again that was closed lately.
#[utoipa::path(
    post,
    path = "/customer-tickets/{id}/replies",
    tag = "customer tickets",
    params(("id" = Uuid, Path)),
    request_body = CustomerReplyInput,
    responses((status = 201, body = CustomerTicket), (status = "4XX", body = ErrorBody)),
)]
pub async fn reply_to_ticket(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<CustomerReplyInput>,
) -> ApiResult<(StatusCode, Json<CustomerTicket>)> {
    let created = customer_tickets::reply_to_ticket(&state.ctx, &actor, id, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
