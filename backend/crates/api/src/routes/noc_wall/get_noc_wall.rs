//! `GET /api/noc-wall`

use axum::{Json, extract::State};
use domain::noc_wall::{NocWall, WallSort, WallStatus};
use serde::Deserialize;
use services::noc_wall;
use utoipa::IntoParams;

use super::super::monitoring::link_filter_query::LinkFilterQuery;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Chooses the problems and the order.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct NocWallQuery {
    /// Only down or only weak links. Both if left out.
    status: Option<WallStatus>,
    /// What comes first. The longest problem if left out.
    sort: Option<WallSort>,
}

/// Lists the links that are down or weak across all projects, with counts.
#[utoipa::path(
    get,
    path = "/noc-wall",
    tag = "noc_wall",
    params(LinkFilterQuery, NocWallQuery),
    responses((status = 200, body = NocWall), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_noc_wall(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(filter): ApiQuery<LinkFilterQuery>,
    ApiQuery(query): ApiQuery<NocWallQuery>,
) -> ApiResult<Json<NocWall>> {
    Ok(Json(
        noc_wall::get_noc_wall(
            &state.ctx,
            &actor,
            filter.into(),
            query.status,
            query.sort.unwrap_or(WallSort::Longest),
        )
        .await?,
    ))
}
