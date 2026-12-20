use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::entities::{Chore, LedgerEntry};
use crate::domain::repositories::{ChoreFilter, ChoreRepository};
use crate::infrastructure::memory::{check_version, lock, MemoryStore};
use crate::shared::error::{AppError, Result};

/// Fake chore repository.
pub struct MemoryChores {
    store: Arc<MemoryStore>,
}

impl MemoryChores {
    /// Construct with shared state.
    #[must_use]
    pub fn new(store: Arc<MemoryStore>) -> Self {
        Self { store }
    }
}

#[async_trait]
impl ChoreRepository for MemoryChores {
    async fn list(&self, filter: ChoreFilter) -> Result<Vec<Chore>> {
        let mut rows: Vec<Chore> = lock(&self.store.chores)
            .iter()
            .filter(|c| {
                c.family_id == filter.family_id
                    && filter.child_id.is_none_or(|id| c.assignee_id == id)
                    && filter.status.is_none_or(|s| c.status == s)
            })
            .cloned()
            .collect();
        rows.sort_by_key(|c| std::cmp::Reverse(c.created_at));
        Ok(rows)
    }

    async fn get(&self, id: Uuid) -> Result<Chore> {
        lock(&self.store.chores)
            .iter()
            .find(|c| c.id == id)
            .cloned()
            .ok_or_else(|| AppError::not_found("chore not found"))
    }

    async fn insert(&self, chore: &Chore) -> Result<Chore> {
        lock(&self.store.chores).push(chore.clone());
        Ok(chore.clone())
    }

    async fn update_with_ledger(
        &self,
        chore: &Chore,
        expected_version: u32,
        entry: Option<&LedgerEntry>,
    ) -> Result<Chore> {
        let mut chores = lock(&self.store.chores);
        let current = chores
            .iter_mut()
            .find(|c| c.id == chore.id)
            .ok_or_else(|| AppError::not_found("chore not found"))?;
        check_version(current.version, expected_version)?;
        *current = chore.clone();
        if let Some(entry) = entry {
            lock(&self.store.ledger).push(entry.clone());
        }
        Ok(chore.clone())
    }
}
