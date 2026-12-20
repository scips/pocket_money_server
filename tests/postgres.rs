//! Database integration tests. Ignored by default: run with
//! `DATABASE_URL=... cargo test --test postgres -- --ignored` (CI provides a
//! Postgres service). These exercise the real adapters that unit tests cannot.

use chrono::{TimeZone, Utc};
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use uuid::Uuid;

use pocket_money_server::domain::entities::{
    Allowance, Cadence, Child, Chore, ChoreStatus, LedgerEntry, LedgerType, Payout,
    RefreshTokenRecord, Role, User,
};
use pocket_money_server::domain::repositories::{
    AllowanceRepository, ChildRepository, ChoreFilter, ChoreRepository, LedgerRepository,
    PayoutRepository, RefreshTokenRepository, UserRepository,
};
use pocket_money_server::infrastructure::postgres::PostgresRepositories;
use pocket_money_server::shared::error::AppError;
use pocket_money_server::shared::money::Currency;

async fn pool() -> PgPool {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL required for DB tests");
    let pool = PgPoolOptions::new()
        .connect(&url)
        .await
        .expect("could not connect to test database");
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("migrations failed");
    pool
}

fn now() -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 6, 1, 0, 0, 0).unwrap()
}

#[tokio::test]
#[ignore = "requires DATABASE_URL"]
async fn postgres_repositories_round_trip_all_entities() {
    let pool = pool().await;
    let repos = PostgresRepositories::new(pool.clone());
    let family_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    let child_id = Uuid::new_v4();
    let usd = Currency::parse("USD").unwrap();

    sqlx::query("INSERT INTO families (id, name) VALUES ($1, $2)")
        .bind(family_id)
        .bind("Test family")
        .execute(&pool)
        .await
        .unwrap();

    repos
        .users
        .insert(&User {
            id: user_id,
            family_id,
            email: format!("parent-{}@example.test", Uuid::new_v4()),
            password_hash: "argon2-hash".to_owned(),
            role: Role::Parent,
            display_name: "Parent".to_owned(),
        })
        .await
        .unwrap();
    assert!(repos
        .users
        .find_by_email("missing@example.test")
        .await
        .unwrap()
        .is_none());

    repos
        .children
        .insert(&Child::new(child_id, family_id, "Ada".to_owned(), None, now()).unwrap())
        .await
        .unwrap();
    assert_eq!(
        repos
            .children
            .list_by_family(family_id)
            .await
            .unwrap()
            .len(),
        1
    );

    let allowance = Allowance::new(
        Uuid::new_v4(),
        child_id,
        1000,
        usd.clone(),
        Cadence::Weekly,
        chrono::NaiveDate::from_ymd_opt(2026, 5, 1).unwrap(),
        now(),
    )
    .unwrap();
    repos.allowances.insert(&allowance).await.unwrap();
    assert_eq!(
        repos
            .allowances
            .active_for_child(child_id)
            .await
            .unwrap()
            .unwrap()
            .id,
        allowance.id
    );

    let payout = Payout::new(Uuid::new_v4(), child_id, 500, usd.clone(), now(), None).unwrap();
    let entry = LedgerEntry::new(
        Uuid::new_v4(),
        child_id,
        LedgerType::Adjustment,
        -500,
        usd.clone(),
        payout.id,
        now(),
    );
    repos
        .payouts
        .insert_with_ledger(&payout, &entry)
        .await
        .unwrap();
    assert_eq!(
        repos.payouts.sum_through(child_id, now()).await.unwrap(),
        500
    );
    assert_eq!(repos.ledger.list_by_child(child_id).await.unwrap().len(), 1);

    let token = RefreshTokenRecord {
        id: Uuid::new_v4(),
        user_id,
        token_hash: format!("hash-{}", Uuid::new_v4()),
        expires_at: now(),
        revoked_at: None,
    };
    repos.refresh_tokens.insert(&token).await.unwrap();
    repos
        .refresh_tokens
        .revoke(&token.token_hash)
        .await
        .unwrap();
    assert!(repos
        .refresh_tokens
        .find_by_hash(&token.token_hash)
        .await
        .unwrap()
        .unwrap()
        .revoked_at
        .is_some());

    let chore = Chore::new(
        Uuid::new_v4(),
        family_id,
        child_id,
        "Dishes".to_owned(),
        None,
        250,
        usd,
        None,
        now(),
    )
    .unwrap();
    repos.chores.insert(&chore).await.unwrap();
    assert_eq!(
        repos
            .chores
            .list(ChoreFilter {
                family_id,
                ..Default::default()
            })
            .await
            .unwrap()
            .len(),
        1
    );
    let updated = chore.advanced(ChoreStatus::Claimed, None, now());
    repos
        .chores
        .update_with_ledger(&updated, 1, None)
        .await
        .unwrap();
    assert_eq!(
        repos.chores.get(chore.id).await.unwrap().status,
        ChoreStatus::Claimed
    );
}

#[tokio::test]
#[ignore = "requires DATABASE_URL"]
async fn stale_version_yields_conflict() {
    let pool = pool().await;
    let repos = PostgresRepositories::new(pool);
    let family_id = Uuid::new_v4();
    let child_id = Uuid::new_v4();
    sqlx::query("INSERT INTO families (id, name) VALUES ($1, $2)")
        .bind(family_id)
        .bind("Conflict family")
        .execute(&repos.pool)
        .await
        .unwrap();
    let child = Child::new(child_id, family_id, "Ada".to_owned(), None, now()).unwrap();
    repos.children.insert(&child).await.unwrap();

    let stale = child.bumped(now());
    let error = repos.children.update(&stale, 99).await.unwrap_err();
    assert!(matches!(
        error,
        AppError::Conflict {
            expected: 99,
            actual: 1
        }
    ));
}
