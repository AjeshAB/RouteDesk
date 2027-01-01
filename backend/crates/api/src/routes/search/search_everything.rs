//! `GET /api/search`

use axum::{Json, extract::State};
use domain::search::{SearchGroup, SearchKind};
use serde::Deserialize;
use utoipa::IntoParams;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// What to look for.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct SearchQuery {
    /// At least 2 characters. A match has every word, in any of its fields.
    text: String,
    /// Returns more matches, of this kind only.
    kind: Option<SearchKind>,
}

/// Searches every record that the person can open, by any of its details.
#[utoipa::path(
    get,
    path = "/search",
    tag = "search",
    params(SearchQuery),
    responses((status = 200, body = Vec<SearchGroup>), (status = "4XX", body = ErrorBody)),
)]
pub async fn search_everything(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(query): ApiQuery<SearchQuery>,
) -> ApiResult<Json<Vec<SearchGroup>>> {
    Ok(Json(
        services::search::search_everything(&state.ctx, &actor, &query.text, query.kind).await?,
    ))
}
