//! `GET /api/files`

use axum::{Json, extract::State};
use domain::files::StoredFile;
use services::files;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser, OwnerQuery},
    state::AppState,
};

/// Lists the files of a project, location, ISP or link, newest first.
#[utoipa::path(
    get,
    path = "/files",
    tag = "files",
    params(OwnerQuery),
    responses((status = 200, body = Vec<StoredFile>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_files(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(owner): ApiQuery<OwnerQuery>,
) -> ApiResult<Json<Vec<StoredFile>>> {
    Ok(Json(
        files::list_files(&state.ctx, &actor, owner.into()).await?,
    ))
}
