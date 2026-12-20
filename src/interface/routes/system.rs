//! Health and contract endpoints.

use std::sync::LazyLock;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use serde_json::{json, Value};

use crate::interface::AppState;

static OPENAPI: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../docs/openapi.json")).unwrap_or_else(|_| json!({}))
});

/// Build system routes.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/health", axum::routing::get(health))
        .route("/health/ready", axum::routing::get(ready))
        .route("/v1/openapi.json", axum::routing::get(openapi))
}

/// Liveness probe.
pub async fn health() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}

/// Readiness probe: checks the database when one is configured.
pub async fn ready(State(state): State<AppState>) -> Response {
    match &state.pool {
        None => StatusCode::OK.into_response(),
        Some(pool) => match sqlx::query_scalar::<_, i32>("SELECT 1")
            .fetch_one(pool)
            .await
        {
            Ok(_) => StatusCode::OK.into_response(),
            Err(_) => StatusCode::SERVICE_UNAVAILABLE.into_response(),
        },
    }
}

/// The checked-in `OpenAPI` document (ADR-0008).
pub async fn openapi() -> Json<&'static Value> {
    Json(&OPENAPI)
}
