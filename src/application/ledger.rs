//! Ledger read use-cases.

use std::sync::Arc;

use uuid::Uuid;

use crate::domain::entities::LedgerEntry;
use crate::domain::repositories::LedgerRepository;
use crate::shared::error::Result;

/// Ledger use-cases.
#[derive(Clone)]
pub struct LedgerService {
    ledger: Arc<dyn LedgerRepository>,
}

impl LedgerService {
    /// Construct the service.
    #[must_use]
    pub fn new(ledger: Arc<dyn LedgerRepository>) -> Self {
        Self { ledger }
    }

    /// Append-only entries for a child, oldest first.
    ///
    /// # Errors
    /// Returns a repository error if the store fails.
    pub async fn list(&self, child_id: Uuid) -> Result<Vec<LedgerEntry>> {
        self.ledger.list_by_child(child_id).await
    }
}
