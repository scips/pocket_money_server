use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::entities::Child;
use crate::shared::error::Result;

/// Persistence seam for children.
#[async_trait]
pub trait ChildRepository: Send + Sync {
    /// All children in a family.
    async fn list_by_family(&self, family_id: Uuid) -> Result<Vec<Child>>;
    /// A child by id.
    async fn get(&self, id: Uuid) -> Result<Child>;
    /// Insert a child.
    async fn insert(&self, child: &Child) -> Result<Child>;
    /// Update a child only if `expected_version` matches, else `Conflict`.
    async fn update(&self, child: &Child, expected_version: u32) -> Result<Child>;
}
