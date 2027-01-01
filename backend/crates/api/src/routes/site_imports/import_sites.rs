//! `POST /api/projects/{id}/site-import`

use axum::{Json, extract::State, http::StatusCode};
use domain::site_imports::ImportCounts;
use services::site_imports;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiFile, ApiPath, CurrentUser},
    state::AppState,
};

/// Adds the locations and links of a spreadsheet, or nothing if it has mistakes.
#[utoipa::path(
    post,
    path = "/projects/{id}/site-import",
    tag = "site_imports",
    params(("id" = Uuid, Path)),
    request_body(content = ApiFile, content_type = "application/octet-stream"),
    responses((status = 201, body = ImportCounts), (status = "4XX", body = ErrorBody)),
)]
pub async fn import_sites(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiFile(file): ApiFile,
) -> ApiResult<(StatusCode, Json<ImportCounts>)> {
    let counts = site_imports::import_sites(&state.ctx, &actor, id, file).await?;
    Ok((StatusCode::CREATED, Json(counts)))
}
