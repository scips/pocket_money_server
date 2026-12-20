//! Uniform, safe error responses. Raw driver text never reaches a client.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

use crate::shared::error::AppError;

#[derive(Debug, Serialize)]
struct ErrorEnvelope {
    error: ErrorDetail,
}

#[derive(Debug, Serialize)]
struct ErrorDetail {
    kind: &'static str,
    message: &'static str,
}

/// An HTTP error with a stable kind and a client-safe message.
#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    body: ErrorEnvelope,
}

impl ApiError {
    /// Construct an error with an explicit status, kind, and safe message.
    #[must_use]
    pub fn new(status: StatusCode, kind: &'static str, message: &'static str) -> Self {
        Self {
            status,
            body: ErrorEnvelope {
                error: ErrorDetail { kind, message },
            },
        }
    }

    /// A malformed request (400).
    #[must_use]
    pub fn bad_request(message: &'static str) -> Self {
        Self::new(StatusCode::BAD_REQUEST, "validation", message)
    }

    /// An unprocessable but syntactically valid request (422).
    #[must_use]
    pub fn unprocessable(message: &'static str) -> Self {
        Self::new(StatusCode::UNPROCESSABLE_ENTITY, "validation", message)
    }

    /// Missing or invalid credentials (401).
    #[must_use]
    pub fn unauthorized() -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            "auth",
            "Authentication is required",
        )
    }
}

impl From<AppError> for ApiError {
    fn from(error: AppError) -> Self {
        match error {
            AppError::Validation(_) => Self::unprocessable("The request is invalid"),
            AppError::NotFound(_) => Self::new(
                StatusCode::NOT_FOUND,
                "notFound",
                "The resource was not found",
            ),
            AppError::Unauthorized(_) => Self::unauthorized(),
            AppError::Forbidden(_) => Self::new(
                StatusCode::FORBIDDEN,
                "auth",
                "This action is not permitted",
            ),
            AppError::Conflict { .. } => Self::new(
                StatusCode::PRECONDITION_FAILED,
                "conflict",
                "The resource changed; resync and retry",
            ),
            AppError::Internal(_) => Self::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal",
                "An internal error occurred",
            ),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(self.body)).into_response()
    }
}
