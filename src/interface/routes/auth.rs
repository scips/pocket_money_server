//! Authentication routes.

use axum::extract::State;
use axum::response::Response;
use axum::routing::post;
use axum::{Json, Router};

use crate::application::{AccessToken, TokenPair};
use crate::interface::http::{
    no_content, ApiError, LoginRequest, LogoutRequest, Principal, RefreshRequest, SafeJson,
};
use crate::interface::AppState;

/// Build auth routes.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/v1/auth/login", post(login))
        .route("/v1/auth/refresh", post(refresh))
        .route("/v1/auth/logout", post(logout))
}

async fn login(
    State(state): State<AppState>,
    SafeJson(request): SafeJson<LoginRequest>,
) -> Result<Json<TokenPair>, ApiError> {
    request.validate()?;
    let tokens = state
        .services
        .auth
        .login(&request.email, &request.password)
        .await?;
    Ok(Json(tokens))
}

async fn refresh(
    State(state): State<AppState>,
    SafeJson(request): SafeJson<RefreshRequest>,
) -> Result<Json<AccessToken>, ApiError> {
    let token = state.services.auth.refresh(&request.refresh_token).await?;
    Ok(Json(token))
}

async fn logout(
    State(state): State<AppState>,
    _principal: Principal,
    SafeJson(request): SafeJson<LogoutRequest>,
) -> Result<Response, ApiError> {
    state.services.auth.logout(&request.refresh_token).await?;
    Ok(no_content())
}
