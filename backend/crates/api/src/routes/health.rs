//! `GET /api/health`

use axum::{extract::State, http::StatusCode};

use crate::{error::ApiResult, state::AppState};

/// Says whether the API is running and can reach its database.
#[utoipa::path(get, path = "/health", tag = "health", responses((status = 204)))]
pub async fn health(State(state): State<AppState>) -> ApiResult<StatusCode> {
    state
        .ctx
        .pool
        .acquire()
        .await
        .map_err(services::ServiceError::from)?;
    Ok(StatusCode::NO_CONTENT)
}
