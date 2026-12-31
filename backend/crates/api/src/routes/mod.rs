//! Endpoints: one folder per feature, one file per endpoint.

mod auth;
mod devices;
mod health;
mod modules;
mod role_sets;
mod roles;
mod users;

use utoipa::OpenApi;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{openapi::ApiInfo, state::AppState};

/// Collects every endpoint under `/api`.
pub fn router() -> OpenApiRouter<AppState> {
    let features = OpenApiRouter::new()
        .routes(routes!(health::health))
        .merge(auth::router())
        .merge(devices::router())
        .merge(modules::router())
        .merge(role_sets::router())
        .merge(roles::router())
        .merge(users::router());
    OpenApiRouter::with_openapi(ApiInfo::openapi()).nest("/api", features)
}
