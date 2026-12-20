use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::entities::User;
use crate::domain::repositories::UserRepository;
use crate::infrastructure::memory::{lock, MemoryStore};
use crate::shared::error::{AppError, Result};

/// Fake user repository.
pub struct MemoryUsers {
    store: Arc<MemoryStore>,
}

impl MemoryUsers {
    /// Construct with shared state.
    #[must_use]
    pub fn new(store: Arc<MemoryStore>) -> Self {
        Self { store }
    }
}

#[async_trait]
impl UserRepository for MemoryUsers {
    async fn find_by_email(&self, email: &str) -> Result<Option<User>> {
        Ok(lock(&self.store.users)
            .iter()
            .find(|u| u.email == email)
            .cloned())
    }

    async fn get(&self, id: Uuid) -> Result<User> {
        lock(&self.store.users)
            .iter()
            .find(|u| u.id == id)
            .cloned()
            .ok_or_else(|| AppError::not_found("user not found"))
    }

    async fn insert(&self, user: &User) -> Result<User> {
        lock(&self.store.users).push(user.clone());
        Ok(user.clone())
    }
}
