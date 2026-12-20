use async_trait::async_trait;

use crate::domain::entities::RefreshTokenRecord;
use crate::shared::error::Result;

/// Persistence seam for hashed refresh tokens.
#[async_trait]
pub trait RefreshTokenRepository: Send + Sync {
    /// Store a token hash.
    async fn insert(&self, token: &RefreshTokenRecord) -> Result<()>;
    /// Look up a token by its hash.
    async fn find_by_hash(&self, token_hash: &str) -> Result<Option<RefreshTokenRecord>>;
    /// Revoke a token by its hash (idempotent).
    async fn revoke(&self, token_hash: &str) -> Result<()>;
}
