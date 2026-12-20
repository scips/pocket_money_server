//! Child use-cases.

use std::sync::Arc;

use uuid::Uuid;

use crate::domain::entities::Child;
use crate::domain::repositories::ChildRepository;
use crate::shared::clock::Clock;
use crate::shared::error::Result;

/// Child use-cases.
#[derive(Clone)]
pub struct ChildService {
    children: Arc<dyn ChildRepository>,
    clock: Arc<dyn Clock>,
}

impl ChildService {
    /// Construct the service.
    #[must_use]
    pub fn new(children: Arc<dyn ChildRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { children, clock }
    }

    /// List the children in a family.
    ///
    /// # Errors
    /// Returns a repository error if the store fails.
    pub async fn list(&self, family_id: Uuid) -> Result<Vec<Child>> {
        self.children.list_by_family(family_id).await
    }

    /// Get one child.
    ///
    /// # Errors
    /// Returns a not-found or repository error.
    pub async fn get(&self, id: Uuid) -> Result<Child> {
        self.children.get(id).await
    }

    /// Ensure a child belongs to the caller's family.
    ///
    /// # Errors
    /// Returns not-found or forbidden when the child is missing or elsewhere.
    pub async fn ensure_in_family(&self, id: Uuid, family_id: Uuid) -> Result<()> {
        let child = self.children.get(id).await?;
        if child.family_id == family_id {
            Ok(())
        } else {
            Err(crate::shared::error::AppError::Forbidden(
                "child is outside the caller's family".to_owned(),
            ))
        }
    }

    /// Add a child to a family.
    ///
    /// # Errors
    /// Returns [`crate::shared::error::AppError::Validation`] for a bad name.
    pub async fn create(
        &self,
        family_id: Uuid,
        display_name: String,
        avatar_url: Option<String>,
    ) -> Result<Child> {
        let child = Child::new(
            Uuid::new_v4(),
            family_id,
            display_name,
            avatar_url,
            self.clock.now(),
        )?;
        self.children.insert(&child).await
    }
}
