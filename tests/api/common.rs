//! Shared harness and request helpers for the HTTP contract tests.

use std::sync::Arc;

use axum::body::{to_bytes, Body};
use axum::http::{header, HeaderMap, Request, StatusCode};
use axum::Router;
use chrono::{TimeZone, Utc};
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

use pocket_money_server::application::{Dependencies, PasswordHasher, Services};
use pocket_money_server::domain::entities::{Role, User};
use pocket_money_server::infrastructure::auth::{Argon2Hasher, JwtService};
use pocket_money_server::infrastructure::memory::MemoryRepositories;
use pocket_money_server::interface::{router, AppState};
use pocket_money_server::shared::clock::FixedClock;

/// Running app plus credentials for both scopes.
pub(crate) struct Harness {
    pub(crate) app: Router,
    pub(crate) parent_token: String,
    pub(crate) child_token: String,
    pub(crate) refresh_token: String,
}

/// Build an app with in-memory repositories and two seeded users.
pub(crate) async fn harness() -> Harness {
    let repos = MemoryRepositories::default();
    let family_id = Uuid::new_v4();
    let hasher = Argon2Hasher;
    let password_hash = hasher.hash("password123").await.unwrap();
    repos.store.seed_user(User {
        id: Uuid::new_v4(),
        family_id,
        email: "parent@example.test".to_owned(),
        password_hash: password_hash.clone(),
        role: Role::Parent,
        display_name: "Parent".to_owned(),
    });
    repos.store.seed_user(User {
        id: Uuid::new_v4(),
        family_id,
        email: "child@example.test".to_owned(),
        password_hash,
        role: Role::Child,
        display_name: "Child".to_owned(),
    });

    let dependencies = Dependencies {
        users: repos.users.clone(),
        refresh_tokens: repos.refresh_tokens.clone(),
        children: repos.children.clone(),
        allowances: repos.allowances.clone(),
        payouts: repos.payouts.clone(),
        chores: repos.chores.clone(),
        ledger: repos.ledger.clone(),
        hasher: Arc::new(Argon2Hasher),
        tokens: Arc::new(JwtService::new(vec![42; 32])),
        clock: Arc::new(FixedClock::new(
            Utc.with_ymd_and_hms(2026, 6, 1, 0, 0, 0).unwrap(),
        )),
        access_ttl_secs: 900,
        refresh_ttl_secs: 2_592_000,
    };
    let app = router(AppState::memory(Arc::new(Services::new(&dependencies))));

    let parent = login(&app, "parent@example.test").await;
    let child = login(&app, "child@example.test").await;
    Harness {
        app,
        parent_token: parent["access_token"].as_str().unwrap().to_owned(),
        child_token: child["access_token"].as_str().unwrap().to_owned(),
        refresh_token: parent["refresh_token"].as_str().unwrap().to_owned(),
    }
}

/// Log in and return the token pair.
pub(crate) async fn login(app: &Router, email: &str) -> Value {
    let (status, _, body) = call(
        app,
        "POST",
        "/v1/auth/login",
        None,
        None,
        Some(json!({ "email": email, "password": "password123" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "login failed for {email}: {body:?}");
    body.unwrap()
}

/// Issue a request and return `(status, headers, parsed JSON body)`.
pub(crate) async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    if_match: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, HeaderMap, Option<Value>) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    if let Some(if_match) = if_match {
        builder = builder.header(header::IF_MATCH, if_match);
    }
    if body.is_some() {
        builder = builder.header(header::CONTENT_TYPE, "application/json");
    }
    let request = builder
        .body(
            body.map(|value| Body::from(value.to_string()))
                .unwrap_or_else(Body::empty),
        )
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = to_bytes(response.into_body(), 1_048_576).await.unwrap();
    let parsed = if bytes.is_empty() {
        None
    } else {
        Some(serde_json::from_slice::<Value>(&bytes).unwrap())
    };
    (status, headers, parsed)
}

/// Create a child and return its id.
pub(crate) async fn create_child(h: &Harness, name: &str) -> Uuid {
    let (status, _, body) = call(
        &h.app,
        "POST",
        "/v1/children",
        Some(&h.parent_token),
        None,
        Some(json!({ "display_name": name })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body:?}");
    Uuid::parse_str(body.unwrap()["id"].as_str().unwrap()).unwrap()
}
