use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::entities::LedgerEntry;
use crate::domain::repositories::LedgerRepository;
use crate::infrastructure::memory::{lock, MemoryStore};
use crate::shared::error::Result;

/// Fake ledger repository.
pub struct MemoryLedger {
    store: Arc<MemoryStore>,
}

impl MemoryLedger {
    /// Construct with shared state.
    #[must_use]
    pub fn new(store: Arc<MemoryStore>) -> Self {
        Self { store }
    }
}

#[async_trait]
impl LedgerRepository for MemoryLedger {
    async fn list_by_child(&self, child_id: Uuid) -> Result<Vec<LedgerEntry>> {
        let mut rows: Vec<LedgerEntry> = lock(&self.store.ledger)
            .iter()
            .filter(|e| e.child_id == child_id)
            .cloned()
            .collect();
        rows.sort_by_key(|e| e.created_at);
        Ok(rows)
    }

    async fn append(&self, entry: &LedgerEntry) -> Result<LedgerEntry> {
        lock(&self.store.ledger).push(entry.clone());
        Ok(entry.clone())
    }
}
