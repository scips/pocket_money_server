use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::entities::Allowance;
use crate::shared::error::Result;

/// Persistence seam for allowances.
#[async_trait]
pub trait AllowanceRepository: Send + Sync {
    /// Every allowance for a child, newest first.
    async fn list_by_child(&self, child_id: Uuid) -> Result<Vec<Allowance>>;
    /// One allowance by id.
    async fn get(&self, id: Uuid) -> Result<Allowance>;
    /// The child's active allowance, if any.
    async fn active_for_child(&self, child_id: Uuid) -> Result<Option<Allowance>>;
    /// Insert an allowance, deactivating any active one in the same transaction.
    async fn insert(&self, allowance: &Allowance) -> Result<Allowance>;
    /// Update only if `expected_version` matches, else `Conflict`.
    async fn update(&self, allowance: &Allowance, expected_version: u32) -> Result<Allowance>;
}
