use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::entities::Child;
use crate::domain::repositories::ChildRepository;
use crate::infrastructure::memory::{check_version, lock, MemoryStore};
use crate::shared::error::{AppError, Result};

/// Fake child repository.
pub struct MemoryChildren {
    store: Arc<MemoryStore>,
}

impl MemoryChildren {
    /// Construct with shared state.
    #[must_use]
    pub fn new(store: Arc<MemoryStore>) -> Self {
        Self { store }
    }
}

#[async_trait]
impl ChildRepository for MemoryChildren {
    async fn list_by_family(&self, family_id: Uuid) -> Result<Vec<Child>> {
        Ok(lock(&self.store.children)
            .iter()
            .filter(|c| c.family_id == family_id)
            .cloned()
            .collect())
    }

    async fn get(&self, id: Uuid) -> Result<Child> {
        lock(&self.store.children)
            .iter()
            .find(|c| c.id == id)
            .cloned()
            .ok_or_else(|| AppError::not_found("child not found"))
    }

    async fn insert(&self, child: &Child) -> Result<Child> {
        lock(&self.store.children).push(child.clone());
        Ok(child.clone())
    }

    async fn update(&self, child: &Child, expected_version: u32) -> Result<Child> {
        let mut children = lock(&self.store.children);
        let current = children
            .iter_mut()
            .find(|c| c.id == child.id)
            .ok_or_else(|| AppError::not_found("child not found"))?;
        check_version(current.version, expected_version)?;
        *current = child.clone();
        Ok(child.clone())
    }
}
