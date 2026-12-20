use std::sync::Arc;

use async_trait::async_trait;
use chrono::Utc;

use crate::domain::entities::RefreshTokenRecord;
use crate::domain::repositories::RefreshTokenRepository;
use crate::infrastructure::memory::{lock, MemoryStore};
use crate::shared::error::Result;

/// Fake refresh-token repository.
pub struct MemoryRefreshTokens {
    store: Arc<MemoryStore>,
}

impl MemoryRefreshTokens {
    /// Construct with shared state.
    #[must_use]
    pub fn new(store: Arc<MemoryStore>) -> Self {
        Self { store }
    }
}

#[async_trait]
impl RefreshTokenRepository for MemoryRefreshTokens {
    async fn insert(&self, token: &RefreshTokenRecord) -> Result<()> {
        lock(&self.store.refresh_tokens).push(token.clone());
        Ok(())
    }

    async fn find_by_hash(&self, token_hash: &str) -> Result<Option<RefreshTokenRecord>> {
        Ok(lock(&self.store.refresh_tokens)
            .iter()
            .find(|t| t.token_hash == token_hash)
            .cloned())
    }

    async fn revoke(&self, token_hash: &str) -> Result<()> {
        if let Some(token) = lock(&self.store.refresh_tokens)
            .iter_mut()
            .find(|t| t.token_hash == token_hash)
        {
            token.revoked_at = Some(Utc::now());
        }
        Ok(())
    }
}
