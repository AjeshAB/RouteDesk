//! `POST /api/tickets/export`

use axum::{
    extract::State,
    http::header,
    response::{IntoResponse, Response},
};
use domain::tickets::TicketQuery;
use serde::Deserialize;
use services::tickets;
use utoipa::ToSchema;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    routes::XLSX,
    state::AppState,
};

/// Which tickets and columns the file has.
#[derive(Deserialize, ToSchema)]
pub struct ExportTicketsRequest {
    /// Filters and order.
    query: TicketQuery,
    /// Keys of the columns after the number and the subject.
    columns: Vec<String>,
    /// Minutes that the reader's clock is ahead of UTC, for the times in the file.
    #[serde(default)]
    utc_offset_minutes: i32,
}

/// Downloads tickets as a spreadsheet.
#[utoipa::path(
    post,
    path = "/tickets/export",
    tag = "tickets",
    request_body = ExportTicketsRequest,
    responses(
        (
            status = 200,
            content_type = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            body = Vec<u8>,
        ),
        (status = "4XX", body = ErrorBody),
    ),
)]
pub async fn export_tickets(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<ExportTicketsRequest>,
) -> ApiResult<Response> {
    let file = tickets::export_tickets(
        &state.ctx,
        &actor,
        &body.query,
        &body.columns,
        body.utc_offset_minutes,
    )
    .await?;
    let headers = [
        (header::CONTENT_TYPE, XLSX),
        (
            header::CONTENT_DISPOSITION,
            "attachment; filename=\"RouteDesk tickets.xlsx\"",
        ),
    ];
    Ok((headers, file).into_response())
}
