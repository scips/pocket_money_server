use axum::http::StatusCode;

use super::common::{call, harness};

#[tokio::test]
async fn health_and_openapi_are_public() {
    let h = harness().await;
    let (status, _, body) = call(&h.app, "GET", "/health", None, None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.unwrap()["status"], "ok");

    let (status, _, body) = call(&h.app, "GET", "/v1/openapi.json", None, None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.unwrap()["openapi"], "3.1.0");
}
