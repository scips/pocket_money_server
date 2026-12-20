//! HTTP surface: axum router, DTOs, extractors, and error mapping.

pub mod http;
pub mod routes;

use std::sync::Arc;

use axum::routing::get;
use axum::Router;
use sqlx::PgPool;
use tower_http::trace::TraceLayer;

use crate::application::Services;

/// State injected into every handler.
#[derive(Clone)]
pub struct AppState {
    /// Application use-cases.
    pub services: Arc<Services>,
    /// Database pool, when running against PostgreSQL.
    pub pool: Option<PgPool>,
}

impl AppState {
    /// Build state from services and an optional pool.
    #[must_use]
    pub const fn new(services: Arc<Services>, pool: Option<PgPool>) -> Self {
        Self { services, pool }
    }

    /// Build state for tests (no database).
    #[must_use]
    pub const fn memory(services: Arc<Services>) -> Self {
        Self {
            services,
            pool: None,
        }
    }
}

/// Assemble the complete router.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(routes::system::health))
        .route("/health/ready", get(routes::system::ready))
        .route("/v1/openapi.json", get(routes::system::openapi))
        .merge(routes::auth::routes())
        .merge(routes::children::routes())
        .merge(routes::allowances::routes())
        .merge(routes::payouts::routes())
        .merge(routes::chores::routes())
        .merge(routes::ledger::routes())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
