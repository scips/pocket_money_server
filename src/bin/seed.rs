//! Dev/bootstrap helper: create a family and one parent login.
//!
//! `DATABASE_URL` is required; `SEED_EMAIL` and `SEED_PASSWORD` are optional
//! (defaults are for local development only). The password is Argon2id-hashed
//! before storage and is never printed.

use std::env;
use std::process::ExitCode;

use pocket_money_server::application::PasswordHasher;
use pocket_money_server::infrastructure::auth::Argon2Hasher;
use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => {
            println!("seeded a parent account (do not use dev defaults in production)");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("seed failed: {message}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), String> {
    dotenvy::dotenv().ok();
    let url = env::var("DATABASE_URL").map_err(|_| "DATABASE_URL is required")?;
    let email = env::var("SEED_EMAIL")
        .unwrap_or_else(|_| "parent@example.test".to_owned())
        .trim()
        .to_lowercase();
    let password = env::var("SEED_PASSWORD").unwrap_or_else(|_| "password123".to_owned());
    if password.len() < 8 {
        return Err("SEED_PASSWORD must be at least 8 characters".to_owned());
    }

    let pool = PgPoolOptions::new()
        .connect(&url)
        .await
        .map_err(|_| "could not connect to the database")?;
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|_| "migration failed")?;

    let hash = Argon2Hasher
        .hash(&password)
        .await
        .map_err(|_| "password hashing failed")?;
    let family_id = Uuid::new_v4();
    sqlx::query("INSERT INTO families (id, name) VALUES ($1, $2)")
        .bind(family_id)
        .bind("Family")
        .execute(&pool)
        .await
        .map_err(|_| "could not create family")?;
    sqlx::query(
        "INSERT INTO users (id, family_id, email, password_hash, role, display_name) \
         VALUES ($1, $2, $3, $4, 'parent', 'Parent')",
    )
    .bind(Uuid::new_v4())
    .bind(family_id)
    .bind(&email)
    .bind(&hash)
    .execute(&pool)
    .await
    .map_err(|_| "could not create parent (email may already exist)")?;
    Ok(())
}
