//! `POST /api/projects/{id}/site-import/preview`

use axum::{Json, extract::State};
use domain::site_imports::ImportPreview;
use services::site_imports;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiFile, ApiPath, CurrentUser},
    state::AppState,
};

/// Checks a filled-in spreadsheet. Saves nothing.
#[utoipa::path(
    post,
    path = "/projects/{id}/site-import/preview",
    tag = "site_imports",
    params(("id" = Uuid, Path)),
    request_body(content = ApiFile, content_type = "application/octet-stream"),
    responses((status = 200, body = ImportPreview), (status = "4XX", body = ErrorBody)),
)]
pub async fn preview_import(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiFile(file): ApiFile,
) -> ApiResult<Json<ImportPreview>> {
    let preview = site_imports::preview_import(&state.ctx, &actor, id, file).await?;
    Ok(Json(preview))
}
