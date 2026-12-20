use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::entities::{LedgerEntry, Payout};
use crate::shared::error::Result;

/// Persistence seam for append-only payouts.
#[async_trait]
pub trait PayoutRepository: Send + Sync {
    /// All payouts for a child, oldest first.
    async fn list_by_child(&self, child_id: Uuid) -> Result<Vec<Payout>>;
    /// Sum of payouts with `paid_at <= through`, in minor units.
    async fn sum_through(&self, child_id: Uuid, through: DateTime<Utc>) -> Result<i64>;
    /// Append a payout and its ledger entry in one transaction.
    async fn insert_with_ledger(&self, payout: &Payout, entry: &LedgerEntry) -> Result<Payout>;
}
