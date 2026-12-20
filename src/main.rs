//! Composition root: config → pool → migrations → adapters → router.

use std::process::ExitCode;
use std::sync::Arc;

use pocket_money_server::application::Services;
use pocket_money_server::config::Config;
use pocket_money_server::infrastructure::auth::{Argon2Hasher, JwtService};
use pocket_money_server::infrastructure::postgres::PostgresRepositories;
use pocket_money_server::interface::{router, AppState};
use pocket_money_server::shared::clock::SystemClock;
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tracing::{error, info};

#[tokio::main]
async fn main() -> ExitCode {
    if let Err(message) = run().await {
        error!(error = %message, "server terminated");
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Start the service. All errors are logged in redacted form.
async fn run() -> Result<(), String> {
    let config = Config::from_env()?;
    init_tracing(&config.log_format, &config.rust_log)?;

    if config.supported_api_major != 1 {
        return Err(format!(
            "unsupported API major {} (this build serves 1)",
            config.supported_api_major
        ));
    }

    let pool = PgPoolOptions::new()
        .connect(&config.database_url)
        .await
        .map_err(|_| "could not connect to the database".to_owned())?;
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|_| "database migration failed".to_owned())?;

    let repositories = PostgresRepositories::new(pool.clone());
    let dependencies = repositories.into_dependencies(
        Arc::new(Argon2Hasher),
        Arc::new(JwtService::new(config.jwt_secret.clone())),
        Arc::new(SystemClock),
        config.access_token_ttl_secs,
        config.refresh_token_ttl_secs,
    );
    let services = Arc::new(Services::new(&dependencies));
    let app = router(AppState::new(services, Some(pool)));

    let listener = TcpListener::bind(&config.bind_addr)
        .await
        .map_err(|_| "could not bind the HTTP address".to_owned())?;
    info!(address = %config.bind_addr, "pocket_money_server listening");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(|_| "HTTP server failed".to_owned())
}

fn init_tracing(format: &str, filter: &str) -> Result<(), String> {
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(true);
    match format {
        "json" => subscriber
            .json()
            .try_init()
            .map_err(|_| "tracing init failed".to_owned()),
        "pretty" => subscriber
            .pretty()
            .try_init()
            .map_err(|_| "tracing init failed".to_owned()),
        _ => subscriber
            .try_init()
            .map_err(|_| "tracing init failed".to_owned()),
    }
}

async fn shutdown_signal() {
    match tokio::signal::ctrl_c().await {
        Ok(()) => info!("shutdown signal received"),
        Err(error) => error!(error = %error, "failed to listen for shutdown signal"),
    }
}
