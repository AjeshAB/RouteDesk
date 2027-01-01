//! `GET /api/users`

use axum::{Json, extract::State};
use domain::{
    shared::{Page, PageRequest},
    users::{User, UserFilter},
};
use serde::Deserialize;
use services::users;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Limits the list.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListUsersQuery {
    /// Part of a name or email.
    search: Option<String>,
    /// Only active, or only deactivated, users.
    is_active: Option<bool>,
    /// Only users with this role, given directly or by a team.
    role_id: Option<Uuid>,
    /// Only users in this team.
    team_id: Option<Uuid>,
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// Lists users, by name.
#[utoipa::path(
    get,
    path = "/users",
    tag = "users",
    params(ListUsersQuery),
    responses((status = 200, body = Page<User>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_users(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(query): ApiQuery<ListUsersQuery>,
) -> ApiResult<Json<Page<User>>> {
    let filter = UserFilter {
        search: query.search.filter(|text| !text.trim().is_empty()),
        is_active: query.is_active,
        role_id: query.role_id,
        team_id: query.team_id,
    };
    let page = PageRequest::new(query.page, query.page_size);
    Ok(Json(
        users::list_users(&state.ctx, &actor, &filter, page).await?,
    ))
}
