//! Chore entity and the monotonic status graph (ADR-0005 / client §7).

use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::shared::error::{AppError, Result};
use crate::shared::money::Currency;

/// Chore lifecycle state. Transitions are strictly forward.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ChoreStatus {
    /// Created, waiting to be claimed.
    Open,
    /// Claimed by a child.
    Claimed,
    /// Approved by a parent.
    Approved,
    /// Paid out by the server.
    Paid,
}

impl ChoreStatus {
    /// Stable API value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Claimed => "claimed",
            Self::Approved => "approved",
            Self::Paid => "paid",
        }
    }

    /// Parse an API value.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "open" => Some(Self::Open),
            "claimed" => Some(Self::Claimed),
            "approved" => Some(Self::Approved),
            "paid" => Some(Self::Paid),
            _ => None,
        }
    }
}

/// Who is attempting a transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Actor {
    /// A child; may only claim.
    Child,
    /// A parent; may approve and pay out.
    Parent,
    /// An internal service; may pay out.
    System,
}

/// Whether `from → to` is a single forward step.
#[must_use]
pub const fn can_transition(from: ChoreStatus, to: ChoreStatus) -> bool {
    matches!(
        (from, to),
        (ChoreStatus::Open, ChoreStatus::Claimed)
            | (ChoreStatus::Claimed, ChoreStatus::Approved)
            | (ChoreStatus::Approved, ChoreStatus::Paid)
    )
}

/// Validate a transition, including the actor's authority.
///
/// # Errors
/// Returns [`AppError::Validation`] for a skipped or backward transition and
/// [`AppError::Forbidden`] when the actor may not perform it.
pub fn transition(from: ChoreStatus, to: ChoreStatus, actor: Actor) -> Result<()> {
    if !can_transition(from, to) {
        return Err(AppError::validation("invalid chore status transition"));
    }
    let allowed = match to {
        ChoreStatus::Claimed => actor == Actor::Child,
        ChoreStatus::Approved => actor == Actor::Parent,
        ChoreStatus::Paid => matches!(actor, Actor::Parent | Actor::System),
        ChoreStatus::Open => false,
    };
    if !allowed {
        return Err(AppError::Forbidden(
            "actor may not perform this transition".to_owned(),
        ));
    }
    Ok(())
}

/// A chore assigned to a child with a fixed reward.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Chore {
    /// Stable identifier.
    pub id: Uuid,
    /// Owning family.
    pub family_id: Uuid,
    /// Child expected to do the chore.
    pub assignee_id: Uuid,
    /// Short title.
    pub title: String,
    /// Optional details.
    pub description: Option<String>,
    /// Reward on approval/payment, in minor units.
    pub reward_minor: i64,
    /// ISO 4217 code.
    pub currency: Currency,
    /// Current lifecycle state.
    pub status: ChoreStatus,
    /// Optional due date (UTC calendar date).
    pub due_date: Option<NaiveDate>,
    /// Parent who approved, if any.
    pub reviewer_id: Option<Uuid>,
    /// Creation instant (UTC).
    pub created_at: DateTime<Utc>,
    /// Last-update instant (UTC).
    pub updated_at: DateTime<Utc>,
    /// Optimistic-concurrency version, starting at 1.
    pub version: u32,
}

impl Chore {
    /// Validate and construct an open chore.
    ///
    /// # Errors
    /// Returns [`AppError::Validation`] for a bad title or negative reward.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: Uuid,
        family_id: Uuid,
        assignee_id: Uuid,
        title: String,
        description: Option<String>,
        reward_minor: i64,
        currency: Currency,
        due_date: Option<NaiveDate>,
        now: DateTime<Utc>,
    ) -> Result<Self> {
        let len = title.trim().len();
        if !(1..=200).contains(&len) {
            return Err(AppError::validation("chore title must be 1-200 characters"));
        }
        if reward_minor < 0 {
            return Err(AppError::validation("chore reward must be non-negative"));
        }
        Ok(Self {
            id,
            family_id,
            assignee_id,
            title,
            description,
            reward_minor,
            currency,
            status: ChoreStatus::Open,
            due_date,
            reviewer_id: None,
            created_at: now,
            updated_at: now,
            version: 1,
        })
    }

    /// Return a copy advanced to `to` with `version` bumped.
    #[must_use]
    pub fn advanced(&self, to: ChoreStatus, reviewer: Option<Uuid>, now: DateTime<Utc>) -> Self {
        Self {
            status: to,
            reviewer_id: reviewer.or(self.reviewer_id),
            updated_at: now,
            version: self.version + 1,
            ..self.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_forward_single_steps_are_allowed() {
        use ChoreStatus::*;
        assert!(can_transition(Open, Claimed));
        assert!(can_transition(Claimed, Approved));
        assert!(can_transition(Approved, Paid));
        assert!(!can_transition(Open, Approved));
        assert!(!can_transition(Claimed, Open));
        assert!(!can_transition(Paid, Claimed));
        assert!(!can_transition(Open, Open));
    }

    #[test]
    fn transitions_respect_actor_scope() {
        use ChoreStatus::*;
        assert!(transition(Open, Claimed, Actor::Child).is_ok());
        assert!(transition(Open, Claimed, Actor::Parent).is_err());
        assert!(transition(Claimed, Approved, Actor::Parent).is_ok());
        assert!(transition(Claimed, Approved, Actor::Child).is_err());
        assert!(transition(Approved, Paid, Actor::Parent).is_ok());
        assert!(transition(Approved, Paid, Actor::System).is_ok());
        assert!(transition(Approved, Paid, Actor::Child).is_err());
    }

    #[test]
    fn status_values_round_trip() {
        for status in [
            ChoreStatus::Open,
            ChoreStatus::Claimed,
            ChoreStatus::Approved,
            ChoreStatus::Paid,
        ] {
            assert_eq!(ChoreStatus::parse(status.as_str()), Some(status));
        }
        assert_eq!(ChoreStatus::parse("done"), None);
    }
}
