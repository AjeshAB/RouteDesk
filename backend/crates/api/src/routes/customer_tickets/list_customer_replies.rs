//! `GET /api/customer-tickets/{id}/replies`

use axum::{Json, extract::State};
use domain::tickets::CustomerReply;
use services::customer_tickets;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Lists what the customer and staff wrote to each other, oldest first.
#[utoipa::path(
    get,
    path = "/customer-tickets/{id}/replies",
    tag = "customer tickets",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Vec<CustomerReply>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_customer_replies(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<Vec<CustomerReply>>> {
    let found = customer_tickets::list_customer_replies(&state.ctx, &actor, id).await?;
    Ok(Json(found))
}
