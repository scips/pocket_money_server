//! Payout routes (parent scope).

use axum::extract::{Path, State};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use uuid::Uuid;

use crate::domain::entities::Payout;
use crate::interface::http::{ApiError, CreatePayoutRequest, Principal, SafeJson};
use crate::interface::routes::require_parent;
use crate::interface::AppState;

/// Build payout routes.
pub fn routes() -> Router<AppState> {
    Router::new().route("/v1/children/{id}/payouts", get(list).post(record))
}

async fn list(
    State(state): State<AppState>,
    principal: Principal,
    Path(child_id): Path<Uuid>,
) -> Result<Json<Vec<Payout>>, ApiError> {
    require_parent(&principal)?;
    state
        .services
        .children
        .ensure_in_family(child_id, principal.family_id)
        .await?;
    Ok(Json(state.services.payouts.list(child_id).await?))
}

async fn record(
    State(state): State<AppState>,
    principal: Principal,
    Path(child_id): Path<Uuid>,
    SafeJson(request): SafeJson<CreatePayoutRequest>,
) -> Result<Response, ApiError> {
    require_parent(&principal)?;
    state
        .services
        .children
        .ensure_in_family(child_id, principal.family_id)
        .await?;
    let (amount_minor, currency, paid_at, note) =
        request.into_domain(state.services.payouts.now())?;
    let payout = state
        .services
        .payouts
        .record(child_id, amount_minor, currency, paid_at, note)
        .await?;
    Ok((axum::http::StatusCode::CREATED, Json(payout)).into_response())
}
