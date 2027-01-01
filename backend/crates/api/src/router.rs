//! Assembling the application.

use axum::{
    Router,
    http::{HeaderValue, StatusCode, header},
    middleware::from_fn_with_state,
};
use tower_http::{
    limit::RequestBodyLimitLayer, set_header::SetResponseHeaderLayer, trace::TraceLayer,
};

use crate::{error::ApiError, middleware::check_origin, routes, state::AppState};

/// Plenty for JSON. File uploads will need their own limit.
const MAX_BODY_BYTES: usize = 256 * 1024;

/// Builds the API with all endpoints and general checks.
pub fn build_router(state: AppState) -> Router {
    let (router, _) = routes::router().split_for_parts();
    router
        .fallback(|| async {
            ApiError::new(
                StatusCode::NOT_FOUND,
                "not_found",
                "This address does not exist.",
            )
        })
        .layer(from_fn_with_state(state.clone(), check_origin))
        .layer(RequestBodyLimitLayer::new(MAX_BODY_BYTES))
        // Answers are personal, so no browser or proxy may keep them.
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
