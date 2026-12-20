//! Chore use-cases: listing, creation, and guarded status transitions.

use std::sync::Arc;

use chrono::NaiveDate;
use uuid::Uuid;

use crate::application::ports::Principal;
use crate::domain::entities::{transition, Actor, Chore, ChoreStatus, LedgerEntry, LedgerType};
use crate::domain::repositories::{ChildRepository, ChoreFilter, ChoreRepository};
use crate::shared::clock::Clock;
use crate::shared::error::{AppError, Result};
use crate::shared::money::Currency;

/// The only supported mutation actions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChoreAction {
    /// Child claims an open chore.
    Claim,
    /// Parent approves a claimed chore.
    Approve,
    /// Parent (or server) pays an approved chore.
    Pay,
}

impl ChoreAction {
    /// Parse an action name.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "claim" => Some(Self::Claim),
            "approve" => Some(Self::Approve),
            "pay" => Some(Self::Pay),
            _ => None,
        }
    }

    /// Target status for this action.
    #[must_use]
    pub const fn target(self) -> ChoreStatus {
        match self {
            Self::Claim => ChoreStatus::Claimed,
            Self::Approve => ChoreStatus::Approved,
            Self::Pay => ChoreStatus::Paid,
        }
    }
}

/// Chore use-cases.
#[derive(Clone)]
pub struct ChoreService {
    chores: Arc<dyn ChoreRepository>,
    children: Arc<dyn ChildRepository>,
    clock: Arc<dyn Clock>,
}

impl ChoreService {
    /// Construct the service.
    #[must_use]
    pub fn new(
        chores: Arc<dyn ChoreRepository>,
        children: Arc<dyn ChildRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            chores,
            children,
            clock,
        }
    }

    /// List chores matching a filter.
    ///
    /// # Errors
    /// Returns a repository error if the store fails.
    pub async fn list(&self, filter: ChoreFilter) -> Result<Vec<Chore>> {
        self.chores.list(filter).await
    }

    /// Get one chore.
    ///
    /// # Errors
    /// Returns a not-found or repository error.
    pub async fn get(&self, id: Uuid) -> Result<Chore> {
        self.chores.get(id).await
    }

    /// Create an open chore assigned to a child of the same family.
    ///
    /// # Errors
    /// Returns validation, not-found, or repository errors.
    #[allow(clippy::too_many_arguments)]
    pub async fn create(
        &self,
        family_id: Uuid,
        assignee_id: Uuid,
        title: String,
        description: Option<String>,
        reward_minor: i64,
        currency: Currency,
        due_date: Option<NaiveDate>,
    ) -> Result<Chore> {
        let assignee = self.children.get(assignee_id).await?;
        if assignee.family_id != family_id {
            return Err(AppError::Forbidden(
                "assignee is not in the family".to_owned(),
            ));
        }
        let chore = Chore::new(
            Uuid::new_v4(),
            family_id,
            assignee_id,
            title,
            description,
            reward_minor,
            currency,
            due_date,
            self.clock.now(),
        )?;
        self.chores.insert(&chore).await
    }

    /// Transition a chore after checking the status graph and the caller's
    /// scope. Paying appends the reward to the ledger in the same transaction.
    ///
    /// # Errors
    /// Returns validation, forbidden, not-found, or conflict errors.
    pub async fn transition(
        &self,
        id: Uuid,
        action: ChoreAction,
        principal: &Principal,
        expected_version: u32,
    ) -> Result<Chore> {
        let chore = self.chores.get(id).await?;
        if chore.family_id != principal.family_id {
            return Err(AppError::Forbidden(
                "chore is outside the caller's family".to_owned(),
            ));
        }
        let actor = match principal.role {
            crate::domain::entities::Role::Parent => Actor::Parent,
            crate::domain::entities::Role::Child => Actor::Child,
        };
        let target = action.target();
        transition(chore.status, target, actor)?;

        let reviewer = if target == ChoreStatus::Approved {
            Some(principal.user_id)
        } else {
            None
        };
        let updated = chore.advanced(target, reviewer, self.clock.now());
        let ledger_entry = if target == ChoreStatus::Paid {
            Some(LedgerEntry::new(
                Uuid::new_v4(),
                chore.assignee_id,
                LedgerType::Chore,
                chore.reward_minor,
                chore.currency.clone(),
                chore.id,
                self.clock.now(),
            ))
        } else {
            None
        };
        self.chores
            .update_with_ledger(&updated, expected_version, ledger_entry.as_ref())
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions_parse_and_map_to_status() {
        assert_eq!(ChoreAction::parse("claim"), Some(ChoreAction::Claim));
        assert_eq!(ChoreAction::parse("approve"), Some(ChoreAction::Approve));
        assert_eq!(ChoreAction::parse("pay"), Some(ChoreAction::Pay));
        assert_eq!(ChoreAction::parse("reset"), None);
        assert_eq!(ChoreAction::Claim.target(), ChoreStatus::Claimed);
        assert_eq!(ChoreAction::Approve.target(), ChoreStatus::Approved);
        assert_eq!(ChoreAction::Pay.target(), ChoreStatus::Paid);
    }
}
