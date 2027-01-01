//! Refusing requests that another website makes in a visitor's name.

use axum::{
    extract::{Request, State},
    http::{StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::{error::ApiError, state::AppState};

/// Refuses changes requested from a page that is not ours.
///
/// Browsers add `Origin` to every such request and pages cannot alter it. A
/// request without it does not come from a browser page, so there is no
/// visitor's login to misuse.
pub async fn check_origin(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let is_foreign = request
        .headers()
        .get(header::ORIGIN)
        .is_some_and(|origin| origin.as_bytes() != state.http.app_origin.as_bytes());
    if is_foreign && !request.method().is_safe() {
        return ApiError::new(
            StatusCode::FORBIDDEN,
            "foreign_origin",
            "This request did not come from RouteDesk.",
        )
        .into_response();
    }
    next.run(request).await
}
