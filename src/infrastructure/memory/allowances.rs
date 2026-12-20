use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::entities::Allowance;
use crate::domain::repositories::AllowanceRepository;
use crate::infrastructure::memory::{check_version, lock, MemoryStore};
use crate::shared::error::{AppError, Result};

/// Fake allowance repository.
pub struct MemoryAllowances {
    store: Arc<MemoryStore>,
}

impl MemoryAllowances {
    /// Construct with shared state.
    #[must_use]
    pub fn new(store: Arc<MemoryStore>) -> Self {
        Self { store }
    }
}

#[async_trait]
impl AllowanceRepository for MemoryAllowances {
    async fn list_by_child(&self, child_id: Uuid) -> Result<Vec<Allowance>> {
        let mut rows: Vec<Allowance> = lock(&self.store.allowances)
            .iter()
            .filter(|a| a.child_id == child_id)
            .cloned()
            .collect();
        rows.sort_by_key(|a| std::cmp::Reverse(a.created_at));
        Ok(rows)
    }

    async fn get(&self, id: Uuid) -> Result<Allowance> {
        lock(&self.store.allowances)
            .iter()
            .find(|a| a.id == id)
            .cloned()
            .ok_or_else(|| AppError::not_found("allowance not found"))
    }

    async fn active_for_child(&self, child_id: Uuid) -> Result<Option<Allowance>> {
        Ok(lock(&self.store.allowances)
            .iter()
            .find(|a| a.child_id == child_id && a.active)
            .cloned())
    }

    async fn insert(&self, allowance: &Allowance) -> Result<Allowance> {
        let mut rows = lock(&self.store.allowances);
        if allowance.active {
            for other in rows
                .iter_mut()
                .filter(|a| a.child_id == allowance.child_id && a.active)
            {
                other.active = false;
                other.version += 1;
            }
        }
        rows.push(allowance.clone());
        Ok(allowance.clone())
    }

    async fn update(&self, allowance: &Allowance, expected_version: u32) -> Result<Allowance> {
        let mut rows = lock(&self.store.allowances);
        let current_version = rows
            .iter()
            .find(|a| a.id == allowance.id)
            .ok_or_else(|| AppError::not_found("allowance not found"))?
            .version;
        check_version(current_version, expected_version)?;
        if allowance.active {
            for other in rows
                .iter_mut()
                .filter(|a| a.child_id == allowance.child_id && a.active && a.id != allowance.id)
            {
                other.active = false;
                other.version += 1;
            }
        }
        let target = rows
            .iter_mut()
            .find(|a| a.id == allowance.id)
            .ok_or_else(|| AppError::not_found("allowance not found"))?;
        *target = allowance.clone();
        Ok(allowance.clone())
    }
}
