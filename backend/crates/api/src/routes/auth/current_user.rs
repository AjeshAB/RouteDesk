//! `GET /api/auth/me`

use axum::Json;
use domain::access::Portal;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentSession,
};

/// The signed-in person.
#[derive(Serialize, ToSchema)]
pub struct CurrentUserResponse {
    /// User id.
    id: Uuid,
    /// Login name.
    email: String,
    /// Name shown in the product.
    full_name: String,
    /// Whether they must choose a new password before anything else.
    must_change_password: bool,
    /// Whether they sign in with a code from an authenticator app.
    two_factor_enabled: bool,
    /// Whether a role of theirs needs two-step sign-in that they have not set
    /// up. It comes straight after a new password, before anything else.
    must_set_up_two_factor: bool,
    /// Names of their roles.
    role_names: Vec<String>,
    /// The portal to open.
    portal: Portal,
    /// Keys of everything they may do. Use them to hide what does not apply;
    /// the server checks every request regardless.
    permissions: Vec<String>,
}

/// Returns the signed-in person and everything they may do.
#[utoipa::path(
    get,
    path = "/auth/me",
    tag = "auth",
    responses((status = 200, body = CurrentUserResponse), (status = "4XX", body = ErrorBody)),
)]
pub async fn current_user(
    CurrentSession(current): CurrentSession,
) -> ApiResult<Json<CurrentUserResponse>> {
    let user = current.user;
    let must_set_up_two_factor = user.must_set_up_two_factor();
    Ok(Json(CurrentUserResponse {
        two_factor_enabled: user.two_factor_enabled,
        must_set_up_two_factor,
        id: user.id,
        email: user.email,
        full_name: user.full_name,
        must_change_password: user.must_change_password,
        role_names: user.roles.into_iter().map(|role| role.name).collect(),
        portal: current.actor.portal,
        permissions: current.actor.permissions.keys(),
    }))
}
