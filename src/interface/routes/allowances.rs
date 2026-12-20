//! Allowance and balance routes (parent scope).

use axum::extract::{Path, Query, State};
use axum::response::Response;
use axum::routing::{get, patch};
use axum::{Json, Router};
use uuid::Uuid;

use crate::domain::entities::Allowance;
use crate::interface::http::{
    etag_response, ApiError, BalanceQuery, CreateAllowanceRequest, IfMatch, Principal, SafeJson,
    UpdateAllowanceRequest,
};
use crate::interface::routes::require_parent;
use crate::interface::AppState;

/// Build allowance routes.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/v1/children/{id}/allowances", get(list).post(define))
        .route("/v1/children/{child_id}/balance", get(balance))
        .route("/v1/allowances/{id}", patch(update))
}

async fn list(
    State(state): State<AppState>,
    principal: Principal,
    Path(child_id): Path<Uuid>,
) -> Result<Json<Vec<Allowance>>, ApiError> {
    require_parent(&principal)?;
    state
        .services
        .children
        .ensure_in_family(child_id, principal.family_id)
        .await?;
    Ok(Json(state.services.allowances.list(child_id).await?))
}

async fn balance(
    State(state): State<AppState>,
    principal: Principal,
    Path(child_id): Path<Uuid>,
    Query(query): Query<BalanceQuery>,
) -> Result<Json<crate::application::Balance>, ApiError> {
    require_parent(&principal)?;
    state
        .services
        .children
        .ensure_in_family(child_id, principal.family_id)
        .await?;
    let as_of = query
        .as_of
        .unwrap_or_else(|| state.services.allowances.today());
    Ok(Json(
        state.services.allowances.balance(child_id, as_of).await?,
    ))
}

async fn define(
    State(state): State<AppState>,
    principal: Principal,
    Path(child_id): Path<Uuid>,
    SafeJson(request): SafeJson<CreateAllowanceRequest>,
) -> Result<Response, ApiError> {
    require_parent(&principal)?;
    state
        .services
        .children
        .ensure_in_family(child_id, principal.family_id)
        .await?;
    let (amount_minor, currency, cadence, start_date) = request.into_domain()?;
    let allowance = state
        .services
        .allowances
        .define(child_id, amount_minor, currency, cadence, start_date)
        .await?;
    Ok(etag_response(
        (axum::http::StatusCode::CREATED, Json(allowance)),
        1,
    ))
}

async fn update(
    State(state): State<AppState>,
    principal: Principal,
    Path(id): Path<Uuid>,
    IfMatch(expected_version): IfMatch,
    SafeJson(request): SafeJson<UpdateAllowanceRequest>,
) -> Result<Response, ApiError> {
    require_parent(&principal)?;
    let current = state.services.allowances.get(id).await?;
    state
        .services
        .children
        .ensure_in_family(current.child_id, principal.family_id)
        .await?;
    let patch = request.into_patch()?;
    let updated = state
        .services
        .allowances
        .update(id, patch, expected_version)
        .await?;
    let version = updated.version;
    Ok(etag_response(Json(updated), version))
}
