//! PostgreSQL adapters. Every mutation is one transaction with a version check
//! (ADR-0004/0009). SQL errors are mapped to safe application errors.

mod allowance;
mod child;
mod chore;
mod ledger;
mod payout;
mod refresh_token;
mod user;

use std::sync::Arc;

use sqlx::PgPool;

pub use allowance::PgAllowances;
pub use child::PgChildren;
pub use chore::PgChores;
pub use ledger::PgLedger;
pub use payout::PgPayouts;
pub use refresh_token::PgRefreshTokens;
pub use user::PgUsers;

use crate::application::ports::Dependencies;
use crate::shared::clock::Clock;
use crate::shared::error::AppError;

/// Map a driver error to a safe client error. Details are redacted: raw SQL,
/// constraint names, and connection strings MUST NOT reach clients (§11).
// Kept by value: `map_err` supplies an owned driver error.
#[allow(clippy::needless_pass_by_value)]
pub(crate) fn map_db(error: sqlx::Error) -> AppError {
    match &error {
        sqlx::Error::RowNotFound => AppError::not_found("resource not found"),
        sqlx::Error::Database(db) if db.is_unique_violation() => {
            AppError::validation("a conflicting row already exists")
        }
        _ => AppError::Internal("database operation failed".to_owned()),
    }
}

/// All PostgreSQL repositories, ready to be injected as traits.
#[derive(Clone)]
pub struct PostgresRepositories {
    /// Shared pool.
    pub pool: PgPool,
    /// Users.
    pub users: Arc<PgUsers>,
    /// Refresh tokens.
    pub refresh_tokens: Arc<PgRefreshTokens>,
    /// Children.
    pub children: Arc<PgChildren>,
    /// Allowances.
    pub allowances: Arc<PgAllowances>,
    /// Payouts.
    pub payouts: Arc<PgPayouts>,
    /// Chores.
    pub chores: Arc<PgChores>,
    /// Ledger.
    pub ledger: Arc<PgLedger>,
}

impl PostgresRepositories {
    /// Build every repository from one pool.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self {
            users: Arc::new(PgUsers::new(pool.clone())),
            refresh_tokens: Arc::new(PgRefreshTokens::new(pool.clone())),
            children: Arc::new(PgChildren::new(pool.clone())),
            allowances: Arc::new(PgAllowances::new(pool.clone())),
            payouts: Arc::new(PgPayouts::new(pool.clone())),
            chores: Arc::new(PgChores::new(pool.clone())),
            ledger: Arc::new(PgLedger::new(pool.clone())),
            pool,
        }
    }

    /// Assemble application dependencies with the given ports and clock.
    #[must_use]
    pub fn into_dependencies(
        self,
        hasher: Arc<dyn crate::application::ports::PasswordHasher>,
        tokens: Arc<dyn crate::application::ports::TokenService>,
        clock: Arc<dyn Clock>,
        access_ttl_secs: u64,
        refresh_ttl_secs: u64,
    ) -> Dependencies {
        Dependencies {
            users: self.users,
            refresh_tokens: self.refresh_tokens,
            children: self.children,
            allowances: self.allowances,
            payouts: self.payouts,
            chores: self.chores,
            ledger: self.ledger,
            hasher,
            tokens,
            clock,
            access_ttl_secs,
            refresh_ttl_secs,
        }
    }
}
