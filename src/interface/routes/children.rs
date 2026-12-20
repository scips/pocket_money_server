//! Child routes (parent scope).

use axum::extract::State;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};

use crate::domain::entities::Child;
use crate::interface::http::{ApiError, CreateChildRequest, Principal, SafeJson};
use crate::interface::routes::require_parent;
use crate::interface::AppState;

/// Build child routes.
pub fn routes() -> Router<AppState> {
    Router::new().route("/v1/children", get(list).post(create))
}

async fn list(
    State(state): State<AppState>,
    principal: Principal,
) -> Result<Json<Vec<Child>>, ApiError> {
    require_parent(&principal)?;
    Ok(Json(
        state.services.children.list(principal.family_id).await?,
    ))
}

async fn create(
    State(state): State<AppState>,
    principal: Principal,
    SafeJson(request): SafeJson<CreateChildRequest>,
) -> Result<Response, ApiError> {
    require_parent(&principal)?;
    let child = state
        .services
        .children
        .create(
            principal.family_id,
            request.display_name,
            request.avatar_url,
        )
        .await?;
    Ok((axum::http::StatusCode::CREATED, Json(child)).into_response())
}
