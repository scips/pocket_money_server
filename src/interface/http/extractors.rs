//! Request extractors: authenticated principal and `If-Match` version.

use axum::body::to_bytes;
use axum::extract::{FromRequest, FromRequestParts};
use axum::http::request::Parts;
use axum::http::{header, HeaderValue, Request, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::de::DeserializeOwned;

use crate::application::ports::Principal;
use crate::interface::http::ApiError;
use crate::interface::AppState;

/// Maximum accepted JSON body size (1 MiB).
const MAX_BODY_BYTES: usize = 1_048_576;

/// JSON extractor that converts parse failures into the safe error envelope.
///
/// Unlike `axum::Json`, it never returns framework text to the client.
pub struct SafeJson<T>(pub T);

impl<S, T> FromRequest<S> for SafeJson<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request(
        request: Request<axum::body::Body>,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        let bytes = to_bytes(request.into_body(), MAX_BODY_BYTES)
            .await
            .map_err(|_| ApiError::bad_request("The request body is invalid"))?;
        serde_json::from_slice(&bytes)
            .map(Self)
            .map_err(|_| ApiError::bad_request("The request body is invalid"))
    }
}

// axum 0.8 declares `from_request_parts` as an async trait method; keeping the
// `async` signature avoids a manual `impl Future` even when no await is needed.
#[allow(clippy::unused_async, clippy::unused_async_trait_impl)]
impl FromRequestParts<AppState> for Principal {
    type Rejection = ApiError;

    #[allow(clippy::unused_async, clippy::unused_async_trait_impl)]
    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let header_value = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(ApiError::unauthorized)?;
        let token = header_value
            .strip_prefix("Bearer ")
            .map(str::trim)
            .filter(|token| !token.is_empty())
            .ok_or_else(ApiError::unauthorized)?;
        state.services.auth.authenticate(token).map_err(Into::into)
    }
}

/// Parsed `If-Match` version. Accepts `3`, `"3"`, and `"v3"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IfMatch(pub u32);

#[allow(clippy::unused_async, clippy::unused_async_trait_impl)]
impl FromRequestParts<AppState> for IfMatch {
    type Rejection = ApiError;

    #[allow(clippy::unused_async, clippy::unused_async_trait_impl)]
    async fn from_request_parts(
        parts: &mut Parts,
        _state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let raw = parts
            .headers
            .get(header::IF_MATCH)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| ApiError::bad_request("If-Match header is required"))?;
        parse_version(raw)
            .map(Self)
            .ok_or_else(|| ApiError::bad_request("If-Match header is invalid"))
    }
}

#[must_use]
fn parse_version(raw: &str) -> Option<u32> {
    let value = raw.trim().trim_matches('"').trim();
    let value = value.strip_prefix('v').unwrap_or(value);
    value.parse().ok()
}

/// Add a deterministic `ETag` derived from `version` (ADR-0009).
pub fn etag_response(response: impl IntoResponse, version: u32) -> Response {
    let mut response = response.into_response();
    if let Ok(value) = HeaderValue::from_str(&format!("\"v{version}\"")) {
        response.headers_mut().insert(header::ETAG, value);
    }
    response
}

/// 204 No Content helper.
#[must_use]
pub fn no_content() -> Response {
    StatusCode::NO_CONTENT.into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_supported_if_match_forms() {
        assert_eq!(parse_version("3"), Some(3));
        assert_eq!(parse_version("\"3\""), Some(3));
        assert_eq!(parse_version("\"v3\""), Some(3));
        assert_eq!(parse_version(" v12 "), Some(12));
        assert_eq!(parse_version("*"), None);
        assert_eq!(parse_version("abc"), None);
    }
}
