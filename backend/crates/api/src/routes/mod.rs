//! Endpoints: one folder per feature, one file per endpoint.

mod auth;
mod billing_profiles;
mod contacts;
mod devices;
mod health;
mod history;
mod isps;
mod link_credentials;
mod link_equipment;
mod links;
mod lists;
mod locations;
mod modules;
mod projects;
mod reference;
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
        .merge(modules::router())
        .merge(role_sets::router())
        .merge(roles::router())
        .merge(devices::router())
        .merge(billing_profiles::router())
        .merge(contacts::router())
        .merge(history::router())
        .merge(isps::router())
        .merge(link_credentials::router())
        .merge(link_equipment::router())
        .merge(links::router())
        .merge(lists::router())
        .merge(locations::router())
        .merge(projects::router())
        .merge(reference::router())
        .merge(users::router());
    OpenApiRouter::with_openapi(ApiInfo::openapi()).nest("/api", features)
}
