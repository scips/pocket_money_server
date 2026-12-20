//! Ledger routes (parent scope).

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use uuid::Uuid;

use crate::domain::entities::LedgerEntry;
use crate::interface::http::{ApiError, Principal};
use crate::interface::routes::require_parent;
use crate::interface::AppState;

/// Build ledger routes.
pub fn routes() -> Router<AppState> {
    Router::new().route("/v1/children/{id}/ledger", get(list))
}

async fn list(
    State(state): State<AppState>,
    principal: Principal,
    Path(child_id): Path<Uuid>,
) -> Result<Json<Vec<LedgerEntry>>, ApiError> {
    require_parent(&principal)?;
    state
        .services
        .children
        .ensure_in_family(child_id, principal.family_id)
        .await?;
    Ok(Json(state.services.ledger.list(child_id).await?))
}
