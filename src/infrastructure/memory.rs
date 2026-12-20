//! In-memory repositories. They implement the same traits as PostgreSQL and
//! are used by unit and HTTP tests so no database is required (ADR-0001).

mod allowances;
mod children;
mod chores;
mod ledger;
mod payouts;
mod refresh_tokens;
mod users;

use std::sync::{Arc, Mutex, MutexGuard};

use crate::domain::entities::{
    Allowance, Child, Chore, LedgerEntry, Payout, RefreshTokenRecord, User,
};
use crate::shared::error::{AppError, Result};

pub use allowances::MemoryAllowances;
pub use children::MemoryChildren;
pub use chores::MemoryChores;
pub use ledger::MemoryLedger;
pub use payouts::MemoryPayouts;
pub use refresh_tokens::MemoryRefreshTokens;
pub use users::MemoryUsers;

/// Shared in-memory state behind all fake repositories.
#[derive(Default)]
pub struct MemoryStore {
    pub(crate) users: Mutex<Vec<User>>,
    pub(crate) refresh_tokens: Mutex<Vec<RefreshTokenRecord>>,
    pub(crate) children: Mutex<Vec<Child>>,
    pub(crate) allowances: Mutex<Vec<Allowance>>,
    pub(crate) payouts: Mutex<Vec<Payout>>,
    pub(crate) chores: Mutex<Vec<Chore>>,
    pub(crate) ledger: Mutex<Vec<LedgerEntry>>,
}

impl MemoryStore {
    /// Insert a user directly (test/bootstrap helper).
    pub fn seed_user(&self, user: User) {
        lock(&self.users).push(user);
    }

    /// Number of ledger entries (test helper).
    #[must_use]
    pub fn ledger_len(&self) -> usize {
        lock(&self.ledger).len()
    }

    /// Replace the stored payouts (test helper).
    pub fn set_payouts(&self, payouts: Vec<Payout>) {
        *lock(&self.payouts) = payouts;
    }
}

/// Lock a mutex, recovering from a poisoned state (tests keep running).
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Shared optimistic-concurrency check.
pub(crate) fn check_version(actual: u32, expected: u32) -> Result<()> {
    if actual == expected {
        Ok(())
    } else {
        Err(AppError::Conflict { expected, actual })
    }
}

/// All fake repositories sharing one store, ready for `Dependencies`.
#[derive(Clone)]
pub struct MemoryRepositories {
    /// Shared state.
    pub store: Arc<MemoryStore>,
    /// Users.
    pub users: Arc<MemoryUsers>,
    /// Refresh tokens.
    pub refresh_tokens: Arc<MemoryRefreshTokens>,
    /// Children.
    pub children: Arc<MemoryChildren>,
    /// Allowances.
    pub allowances: Arc<MemoryAllowances>,
    /// Payouts.
    pub payouts: Arc<MemoryPayouts>,
    /// Chores.
    pub chores: Arc<MemoryChores>,
    /// Ledger.
    pub ledger: Arc<MemoryLedger>,
}

impl Default for MemoryRepositories {
    fn default() -> Self {
        let store = Arc::new(MemoryStore::default());
        Self {
            users: Arc::new(MemoryUsers::new(store.clone())),
            refresh_tokens: Arc::new(MemoryRefreshTokens::new(store.clone())),
            children: Arc::new(MemoryChildren::new(store.clone())),
            allowances: Arc::new(MemoryAllowances::new(store.clone())),
            payouts: Arc::new(MemoryPayouts::new(store.clone())),
            chores: Arc::new(MemoryChores::new(store.clone())),
            ledger: Arc::new(MemoryLedger::new(store.clone())),
            store,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_version_reports_both_versions() {
        assert!(check_version(3, 3).is_ok());
        assert_eq!(
            check_version(4, 3),
            Err(AppError::Conflict {
                expected: 3,
                actual: 4
            })
        );
    }
}
