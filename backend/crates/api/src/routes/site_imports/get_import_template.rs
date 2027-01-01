//! `GET /api/projects/{id}/site-import/template`

use axum::{
    extract::State,
    http::header,
    response::{IntoResponse, Response},
};
use services::site_imports;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    routes::XLSX,
    state::AppState,
};

/// Downloads the spreadsheet to fill in.
#[utoipa::path(
    get,
    path = "/projects/{id}/site-import/template",
    tag = "site_imports",
    params(("id" = Uuid, Path)),
    responses(
        (
            status = 200,
            content_type = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            body = Vec<u8>,
        ),
        (status = "4XX", body = ErrorBody),
    ),
)]
pub async fn get_import_template(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Response> {
    let file = site_imports::get_import_template(&state.ctx, &actor, id).await?;
    let headers = [
        (header::CONTENT_TYPE, XLSX),
        (
            header::CONTENT_DISPOSITION,
            "attachment; filename=\"RouteDesk locations.xlsx\"",
        ),
    ];
    Ok((headers, file).into_response())
}
