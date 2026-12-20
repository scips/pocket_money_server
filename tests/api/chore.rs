use axum::http::{header, StatusCode};
use serde_json::json;

use super::common::{call, create_child, harness};

#[tokio::test]
async fn chore_lifecycle_enforces_scope_and_if_match() {
    let h = harness().await;
    let child_id = create_child(&h, "Ada").await;

    let (status, _, body) = call(
        &h.app,
        "POST",
        "/v1/chores",
        Some(&h.parent_token),
        None,
        Some(json!({
            "assignee_id": child_id,
            "title": "Wash dishes",
            "reward_minor": 500,
            "currency": "USD"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body:?}");
    let body = body.unwrap();
    let chore_id = body["id"].as_str().unwrap().to_owned();
    assert_eq!(body["status"], "open");
    assert_eq!(body["version"], 1);

    let detail = format!("/v1/chores/{chore_id}");
    let claim = json!({ "action": "claim" });

    let (status, _, body) = call(
        &h.app,
        "PATCH",
        &detail,
        Some(&h.child_token),
        None,
        Some(claim.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body.unwrap()["error"]["kind"], "validation");

    let (status, _, body) = call(
        &h.app,
        "PATCH",
        &detail,
        Some(&h.parent_token),
        Some("v1"),
        Some(claim.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body.unwrap()["error"]["kind"], "auth");

    let (status, headers, body) = call(
        &h.app,
        "PATCH",
        &detail,
        Some(&h.child_token),
        Some("v1"),
        Some(claim.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body:?}");
    assert_eq!(body.unwrap()["status"], "claimed");
    assert_eq!(headers.get(header::ETAG).unwrap(), "\"v2\"");

    let approve = json!({ "action": "approve" });
    let (status, _, body) = call(
        &h.app,
        "PATCH",
        &detail,
        Some(&h.parent_token),
        Some("v1"),
        Some(approve.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::PRECONDITION_FAILED);
    assert_eq!(body.unwrap()["error"]["kind"], "conflict");

    let (status, headers, body) = call(
        &h.app,
        "PATCH",
        &detail,
        Some(&h.parent_token),
        Some("\"v2\""),
        Some(approve),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body:?}");
    assert_eq!(body.unwrap()["status"], "approved");
    assert_eq!(headers.get(header::ETAG).unwrap(), "\"v3\"");

    let (status, _, body) = call(
        &h.app,
        "PATCH",
        &detail,
        Some(&h.parent_token),
        Some("3"),
        Some(json!({ "action": "pay" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body:?}");
    assert_eq!(body.unwrap()["status"], "paid");

    let ledger_uri = format!("/v1/children/{child_id}/ledger");
    let (status, _, body) = call(
        &h.app,
        "GET",
        &ledger_uri,
        Some(&h.parent_token),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let body = body.unwrap();
    assert_eq!(body[0]["type"], "chore");
    assert_eq!(body[0]["amount_minor"], 500);
}
