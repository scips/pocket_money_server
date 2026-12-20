use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::entities::LedgerEntry;
use crate::shared::error::Result;

/// Persistence seam for the append-only ledger.
#[async_trait]
pub trait LedgerRepository: Send + Sync {
    /// Entries for a child, oldest first.
    async fn list_by_child(&self, child_id: Uuid) -> Result<Vec<LedgerEntry>>;
    /// Append an entry.
    async fn append(&self, entry: &LedgerEntry) -> Result<LedgerEntry>;
}
