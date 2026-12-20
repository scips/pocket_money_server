//! Environment-driven configuration. This module is a leaf: it imports nothing
//! from the rest of the crate (ADR-0007).

use std::env;

/// All runtime settings, parsed once at startup.
///
/// Secrets are read only from the environment; `.env` is a local convenience
/// and never committed. Invalid values fail fast with a clear message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// PostgreSQL connection string (secret).
    pub database_url: String,
    /// HS256 signing key (secret). Long enough for HMAC-SHA256.
    pub jwt_secret: Vec<u8>,
    /// Address the HTTP service binds to.
    pub bind_addr: String,
    /// Access-token lifetime in seconds.
    pub access_token_ttl_secs: u64,
    /// Refresh-token lifetime in seconds.
    pub refresh_token_ttl_secs: u64,
    /// API major this build serves; requests for another major are rejected.
    pub supported_api_major: u32,
    /// Structured-log filter.
    pub rust_log: String,
    /// `json` or `pretty`.
    pub log_format: String,
}

impl Config {
    /// Load configuration from the process environment.
    ///
    /// Loads a local `.env` file if present, then requires `DATABASE_URL` and
    /// `JWT_SECRET`. The signing key MUST be at least 32 bytes outside dev.
    ///
    /// # Errors
    /// Returns a message describing the first invalid or missing setting.
    pub fn from_env() -> Result<Self, String> {
        dotenvy::dotenv().ok();

        let database_url = required("DATABASE_URL")?;
        let jwt_secret_raw = required("JWT_SECRET")?;
        if jwt_secret_raw.len() < 32 {
            return Err("JWT_SECRET must be at least 32 bytes".to_owned());
        }
        let bind_addr = optional("BIND_ADDR", "0.0.0.0:3000");
        let access_token_ttl_secs = parse_u64("ACCESS_TOKEN_TTL_SECS", 900)?;
        let refresh_token_ttl_secs = parse_u64("REFRESH_TOKEN_TTL_SECS", 2_592_000)?;
        let supported_api_major = parse_u32("SUPPORTED_API_MAJOR", 1)?;
        let rust_log = optional("RUST_LOG", "info");
        let log_format = optional("LOG_FORMAT", "json");

        Ok(Self {
            database_url,
            jwt_secret: jwt_secret_raw.into_bytes(),
            bind_addr,
            access_token_ttl_secs,
            refresh_token_ttl_secs,
            supported_api_major,
            rust_log,
            log_format,
        })
    }
}

fn required(name: &str) -> Result<String, String> {
    let value = env::var(name).map_err(|_| format!("{name} is required"))?;
    if value.trim().is_empty() {
        Err(format!("{name} is required"))
    } else {
        Ok(value)
    }
}

fn optional(name: &str, default: &str) -> String {
    env::var(name).unwrap_or_else(|_| default.to_owned())
}

fn parse_u64(name: &str, default: u64) -> Result<u64, String> {
    match env::var(name) {
        Ok(raw) => raw
            .parse::<u64>()
            .map_err(|_| format!("{name} must be a positive integer")),
        Err(_) => Ok(default),
    }
}

fn parse_u32(name: &str, default: u32) -> Result<u32, String> {
    match env::var(name) {
        Ok(raw) => raw
            .parse::<u32>()
            .map_err(|_| format!("{name} must be a positive integer")),
        Err(_) => Ok(default),
    }
}
