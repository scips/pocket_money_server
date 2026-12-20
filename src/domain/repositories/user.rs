use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::entities::User;
use crate::shared::error::Result;

/// Persistence seam for login identities.
#[async_trait]
pub trait UserRepository: Send + Sync {
    /// Find a user by lowercase email.
    async fn find_by_email(&self, email: &str) -> Result<Option<User>>;
    /// A user by id.
    async fn get(&self, id: Uuid) -> Result<User>;
    /// Insert a user (used by bootstrap/seed).
    async fn insert(&self, user: &User) -> Result<User>;
}
