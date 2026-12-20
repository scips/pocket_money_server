//! Chore routes. Parents manage; children may claim.

use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use uuid::Uuid;

use crate::domain::entities::Chore;
use crate::domain::repositories::ChoreFilter;
use crate::interface::http::{
    etag_response, ApiError, ChoreQuery, CreateChoreRequest, IfMatch, Principal, SafeJson,
    UpdateChoreRequest,
};
use crate::interface::routes::require_parent;
use crate::interface::AppState;

/// Build chore routes.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/v1/chores", get(list).post(create))
        .route("/v1/chores/{id}", get(get_one).patch(transition))
}

async fn list(
    State(state): State<AppState>,
    principal: Principal,
    Query(query): Query<ChoreQuery>,
) -> Result<Json<Vec<Chore>>, ApiError> {
    let filter = ChoreFilter {
        family_id: principal.family_id,
        child_id: query.child_id,
        status: query.status()?,
    };
    Ok(Json(state.services.chores.list(filter).await?))
}

async fn get_one(
    State(state): State<AppState>,
    principal: Principal,
    Path(id): Path<Uuid>,
) -> Result<Json<Chore>, ApiError> {
    let chore = state.services.chores.get(id).await?;
    if chore.family_id != principal.family_id {
        return Err(ApiError::new(
            axum::http::StatusCode::FORBIDDEN,
            "auth",
            "This action is not permitted",
        ));
    }
    Ok(Json(chore))
}

async fn create(
    State(state): State<AppState>,
    principal: Principal,
    SafeJson(request): SafeJson<CreateChoreRequest>,
) -> Result<Response, ApiError> {
    require_parent(&principal)?;
    let (assignee_id, title, description, reward_minor, currency, due_date) =
        request.into_domain()?;
    let chore = state
        .services
        .chores
        .create(
            principal.family_id,
            assignee_id,
            title,
            description,
            reward_minor,
            currency,
            due_date,
        )
        .await?;
    Ok((axum::http::StatusCode::CREATED, Json(chore)).into_response())
}

async fn transition(
    State(state): State<AppState>,
    principal: Principal,
    Path(id): Path<Uuid>,
    IfMatch(expected_version): IfMatch,
    SafeJson(request): SafeJson<UpdateChoreRequest>,
) -> Result<Response, ApiError> {
    let action = request.into_action()?;
    let updated = state
        .services
        .chores
        .transition(id, action, &principal, expected_version)
        .await?;
    let version = updated.version;
    Ok(etag_response(Json(updated), version))
}
