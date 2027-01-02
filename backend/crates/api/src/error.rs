//! The one shape in which the API reports errors.

use axum::{
    Json,
    extract::rejection::{JsonRejection, PathRejection, QueryRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use domain::shared::{DomainError, FieldErrors};
use serde::Serialize;
use services::ServiceError;
use utoipa::ToSchema;

/// Body of every error response.
#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorBody {
    /// Stable code for programs, such as `not_signed_in`.
    pub code: &'static str,
    /// Plain message for people.
    pub message: String,
    /// Messages per field, when input was not valid.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<BTreeMap<String, String>>)]
    pub fields: Option<FieldErrors>,
}

/// An error on its way to the caller.
#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    body: ErrorBody,
}

/// Result of a handler.
pub type ApiResult<T> = Result<T, ApiError>;

impl ApiError {
    /// Creates an error without field messages.
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            body: ErrorBody {
                code,
                message: message.into(),
                fields: None,
            },
        }
    }
}

impl From<DomainError> for ApiError {
    fn from(error: DomainError) -> Self {
        let (status, code) = match &error {
            DomainError::InvalidCredentials => (StatusCode::UNAUTHORIZED, "invalid_credentials"),
            DomainError::AccountDeactivated => (StatusCode::FORBIDDEN, "account_deactivated"),
            DomainError::TooManyAttempts => (StatusCode::TOO_MANY_REQUESTS, "too_many_attempts"),
            DomainError::NotSignedIn => (StatusCode::UNAUTHORIZED, "not_signed_in"),
            DomainError::PasswordChangeRequired => {
                (StatusCode::FORBIDDEN, "password_change_required")
            }
            DomainError::TwoFactorSetupRequired => {
                (StatusCode::FORBIDDEN, "two_factor_setup_required")
            }
            DomainError::LoginExpired => (StatusCode::UNAUTHORIZED, "login_expired"),
            DomainError::Forbidden(_) => (StatusCode::FORBIDDEN, "forbidden"),
            DomainError::NotFound(_) => (StatusCode::NOT_FOUND, "not_found"),
            DomainError::Conflict(_) => (StatusCode::CONFLICT, "conflict"),
            DomainError::Validation(_) => (StatusCode::UNPROCESSABLE_ENTITY, "validation"),
        };
        let mut api_error = Self::new(status, code, error.to_string());
        if let DomainError::Validation(fields) = error {
            api_error.body.fields = Some(fields);
        }
        api_error
    }
}

impl From<ServiceError> for ApiError {
    fn from(error: ServiceError) -> Self {
        match error {
            ServiceError::Domain(error) => error.into(),
            ServiceError::Internal(details) => {
                // Details stay in the log. The caller gets a neutral message.
                tracing::error!(%details, "request failed");
                Self::new(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal",
                    "Something went wrong on our side. Please try again.",
                )
            }
        }
    }
}

impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> Self {
        Self::new(rejection.status(), "bad_request", rejection.body_text())
    }
}

impl From<PathRejection> for ApiError {
    fn from(rejection: PathRejection) -> Self {
        Self::new(rejection.status(), "bad_request", rejection.body_text())
    }
}

impl From<QueryRejection> for ApiError {
    fn from(rejection: QueryRejection) -> Self {
        Self::new(rejection.status(), "bad_request", rejection.body_text())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(self.body)).into_response()
    }
}
