//! Requiring a login.

use axum::{extract::FromRequestParts, http::request::Parts};
use domain::{access::Actor, shared::DomainError};
use services::auth::{SignedIn, authenticate};
use uuid::Uuid;

use crate::{cookies::read_session_token, error::ApiError, state::AppState};

/// Any valid login, even one that still uses a temporary password or has yet to
/// set up two-step sign-in.
///
/// Only for the few endpoints such a person needs: who am I, change password,
/// set up two-step sign-in and log out. Everything else takes [`CurrentUser`].
pub struct CurrentSession(pub SignedIn);

impl FromRequestParts<AppState> for CurrentSession {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = read_session_token(&parts.headers, state.http.cookie_secure)
            .ok_or(DomainError::NotSignedIn)?;
        Ok(Self(authenticate(&state.ctx, token).await?))
    }
}

/// A login that is ready to use.
pub struct CurrentUser {
    /// The person, in the form that services expect.
    pub actor: Actor,
    /// The session of this device.
    pub session_id: Uuid,
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let CurrentSession(signed_in) = CurrentSession::from_request_parts(parts, state).await?;
        if signed_in.user.must_change_password {
            return Err(DomainError::PasswordChangeRequired.into());
        }
        if signed_in.user.must_set_up_two_factor() {
            return Err(DomainError::TwoFactorSetupRequired.into());
        }
        Ok(Self {
            actor: signed_in.actor,
            session_id: signed_in.session_id,
        })
    }
}
