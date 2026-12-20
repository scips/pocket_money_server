use std::sync::Arc;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::entities::{LedgerEntry, Payout};
use crate::domain::repositories::PayoutRepository;
use crate::infrastructure::memory::{lock, MemoryStore};
use crate::shared::error::Result;

/// Fake payout repository.
pub struct MemoryPayouts {
    store: Arc<MemoryStore>,
}

impl MemoryPayouts {
    /// Construct with shared state.
    #[must_use]
    pub fn new(store: Arc<MemoryStore>) -> Self {
        Self { store }
    }
}

#[async_trait]
impl PayoutRepository for MemoryPayouts {
    async fn list_by_child(&self, child_id: Uuid) -> Result<Vec<Payout>> {
        let mut rows: Vec<Payout> = lock(&self.store.payouts)
            .iter()
            .filter(|p| p.child_id == child_id)
            .cloned()
            .collect();
        rows.sort_by_key(|p| p.paid_at);
        Ok(rows)
    }

    async fn sum_through(&self, child_id: Uuid, through: DateTime<Utc>) -> Result<i64> {
        Ok(lock(&self.store.payouts)
            .iter()
            .filter(|p| p.child_id == child_id && p.paid_at <= through)
            .map(|p| p.amount_minor)
            .sum())
    }

    async fn insert_with_ledger(&self, payout: &Payout, entry: &LedgerEntry) -> Result<Payout> {
        lock(&self.store.payouts).push(payout.clone());
        lock(&self.store.ledger).push(entry.clone());
        Ok(payout.clone())
    }
}
