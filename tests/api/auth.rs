use axum::http::StatusCode;
use serde_json::json;

use super::common::{call, harness};

#[tokio::test]
async fn auth_login_refresh_and_unauthorized() {
    let h = harness().await;

    let (status, _, body) = call(
        &h.app,
        "POST",
        "/v1/auth/login",
        None,
        None,
        Some(json!({ "email": "parent@example.test", "password": "wrong-password" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let body = body.unwrap();
    assert_eq!(body["error"]["kind"], "auth");
    assert_eq!(body["error"]["message"], "Authentication is required");
    assert!(!body.to_string().contains("password"));

    let (status, _, body) = call(
        &h.app,
        "POST",
        "/v1/auth/refresh",
        None,
        None,
        Some(json!({ "refresh_token": h.refresh_token })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.unwrap()["access_token"].is_string());

    let (status, _, _) = call(&h.app, "GET", "/v1/children", None, None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _, body) = call(
        &h.app,
        "GET",
        "/v1/children",
        Some(&h.child_token),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body.unwrap()["error"]["kind"], "auth");
}

#[tokio::test]
async fn unknown_fields_return_a_safe_envelope() {
    let h = harness().await;
    let (status, _, body) = call(
        &h.app,
        "POST",
        "/v1/children",
        Some(&h.parent_token),
        None,
        Some(json!({ "display_name": "Ada", "role": "admin" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let body = body.unwrap();
    assert_eq!(body["error"]["kind"], "validation");
    assert_eq!(body["error"]["message"], "The request body is invalid");
}
