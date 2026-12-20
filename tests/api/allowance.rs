use axum::http::{header, StatusCode};
use serde_json::json;

use super::common::{call, create_child, harness};

#[tokio::test]
async fn allowance_balance_payout_and_ledger_flow() {
    let h = harness().await;
    let child_id = create_child(&h, "Ada").await;

    let allowance_uri = format!("/v1/children/{child_id}/allowances");
    let (status, headers, body) = call(
        &h.app,
        "POST",
        &allowance_uri,
        Some(&h.parent_token),
        None,
        Some(json!({
            "amount_minor": 1000,
            "currency": "USD",
            "cadence": "weekly",
            "start_date": "2026-05-01"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body:?}");
    assert_eq!(headers.get(header::ETAG).unwrap(), "\"v1\"");

    let balance_uri = format!("/v1/children/{child_id}/balance?as_of=2026-06-01");
    let (status, _, body) = call(
        &h.app,
        "GET",
        &balance_uri,
        Some(&h.parent_token),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let body = body.unwrap();
    assert_eq!(body["accrued_minor"], 4000); // 31 days = 4 whole weeks
    assert_eq!(body["available_minor"], 4000);

    let payout_uri = format!("/v1/children/{child_id}/payouts");
    let (status, _, body) = call(
        &h.app,
        "POST",
        &payout_uri,
        Some(&h.parent_token),
        None,
        Some(json!({ "amount_minor": 5000, "currency": "USD" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body.unwrap()["error"]["kind"], "validation");

    let (status, _, body) = call(
        &h.app,
        "POST",
        &payout_uri,
        Some(&h.parent_token),
        None,
        Some(json!({ "amount_minor": 1500, "currency": "USD", "note": "cash" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body:?}");

    let (status, _, body) = call(
        &h.app,
        "GET",
        &balance_uri,
        Some(&h.parent_token),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let body = body.unwrap();
    assert_eq!(body["paid_out_minor"], 1500);
    assert_eq!(body["available_minor"], 2500);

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
    assert_eq!(body.as_array().unwrap().len(), 1);
    assert_eq!(body[0]["type"], "adjustment");
    assert_eq!(body[0]["amount_minor"], -1500);
}
