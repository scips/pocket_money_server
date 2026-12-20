use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::entities::{Chore, ChoreStatus, LedgerEntry};
use crate::shared::error::Result;

/// Filters accepted by [`ChoreRepository::list`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChoreFilter {
    /// Restrict to one family.
    pub family_id: Uuid,
    /// Optionally restrict to one assignee.
    pub child_id: Option<Uuid>,
    /// Optionally restrict to one status.
    pub status: Option<ChoreStatus>,
}

/// Persistence seam for chores.
#[async_trait]
pub trait ChoreRepository: Send + Sync {
    /// Chores matching a filter, newest first.
    async fn list(&self, filter: ChoreFilter) -> Result<Vec<Chore>>;
    /// A chore by id.
    async fn get(&self, id: Uuid) -> Result<Chore>;
    /// Insert an open chore.
    async fn insert(&self, chore: &Chore) -> Result<Chore>;
    /// Update only if `expected_version` matches, else `Conflict`. When
    /// `entry` is present, the ledger append is part of the same transaction.
    async fn update_with_ledger(
        &self,
        chore: &Chore,
        expected_version: u32,
        entry: Option<&LedgerEntry>,
    ) -> Result<Chore>;
}
