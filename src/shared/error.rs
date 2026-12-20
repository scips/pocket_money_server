//! Safe application errors.
//!
//! `Display` is always a client-safe message; details for server logs are kept
//! separately and MUST NOT be sent to clients (AGENTS.md §6/§11).

use thiserror::Error;

/// Every fallible operation in the service returns this type.
///
/// Variants are exhaustive so handlers can map each kind to a stable HTTP
/// status and message without leaking driver or SQL text.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum AppError {
    /// Bad input or a violated domain invariant.
    #[error("The request is invalid")]
    Validation(String),
    /// The addressed resource does not exist.
    #[error("The resource was not found")]
    NotFound(String),
    /// No valid credentials were supplied.
    #[error("Authentication is required")]
    Unauthorized(String),
    /// The caller is authenticated but not allowed to perform the action.
    #[error("This action is not permitted")]
    Forbidden(String),
    /// An optimistic-concurrency check failed (`If-Match`).
    #[error("The resource changed; resync and retry")]
    Conflict {
        /// Version the client sent.
        expected: u32,
        /// Version actually stored.
        actual: u32,
    },
    /// An unexpected internal failure. Details go to logs only.
    #[error("An internal error occurred")]
    Internal(String),
}

impl AppError {
    /// Stable kind string used in error response bodies.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Validation(_) => "validation",
            Self::NotFound(_) => "notFound",
            Self::Unauthorized(_) | Self::Forbidden(_) => "auth",
            Self::Conflict { .. } => "conflict",
            Self::Internal(_) => "internal",
        }
    }

    /// Internal detail for redacted server logs. Never serialize this.
    #[must_use]
    pub fn details(&self) -> String {
        match self {
            Self::Validation(d)
            | Self::NotFound(d)
            | Self::Unauthorized(d)
            | Self::Forbidden(d)
            | Self::Internal(d) => d.clone(),
            Self::Conflict { expected, actual } => {
                format!("expected version {expected}, found {actual}")
            }
        }
    }

    /// Convenience constructor for a validation failure.
    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation(message.into())
    }

    /// Convenience constructor for a not-found failure.
    pub fn not_found(message: impl Into<String>) -> Self {
        Self::NotFound(message.into())
    }
}

/// Result alias used across all layers.
pub type Result<T> = std::result::Result<T, AppError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_never_contains_details() {
        let err = AppError::Internal("SELECT secret FROM users".to_owned());
        assert_eq!(err.to_string(), "An internal error occurred");
        assert!(err.details().contains("secret"));
    }

    #[test]
    fn kinds_are_stable() {
        assert_eq!(AppError::validation("x").kind(), "validation");
        assert_eq!(AppError::not_found("x").kind(), "notFound");
        assert_eq!(AppError::Unauthorized("x".into()).kind(), "auth");
        assert_eq!(AppError::Forbidden("x".into()).kind(), "auth");
        assert_eq!(
            AppError::Conflict {
                expected: 1,
                actual: 2
            }
            .kind(),
            "conflict"
        );
        assert_eq!(AppError::Internal("x".into()).kind(), "internal");
    }
}
