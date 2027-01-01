//! Reading a file that is the whole body of a request.

use axum::{
    body::Bytes,
    extract::{FromRequest, Request},
    http::StatusCode,
};
use utoipa::ToSchema;

use crate::error::ApiError;

/// A file. The route sets how large it can be with `DefaultBodyLimit`.
#[derive(ToSchema)]
#[schema(value_type = String, format = Binary)]
pub struct ApiFile(pub Vec<u8>);

impl<S: Send + Sync> FromRequest<S> for ApiFile {
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        match Bytes::from_request(request, state).await {
            Ok(bytes) => Ok(Self(bytes.into())),
            Err(rejection) if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE => {
                Err(ApiError::new(
                    StatusCode::PAYLOAD_TOO_LARGE,
                    "file_too_large",
                    "This file is too large. Split it into several files.",
                ))
            }
            Err(rejection) => Err(ApiError::new(
                rejection.status(),
                "bad_request",
                "The file did not arrive in full. Please try again.",
            )),
        }
    }
}
