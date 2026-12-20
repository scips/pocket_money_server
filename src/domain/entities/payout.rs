//! Payout entity and the no-overdraw rule (ADR-0011).

use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::shared::error::{AppError, Result};
use crate::shared::money::Currency;

/// A parent-recorded cash-out. Append-only: never updated or deleted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Payout {
    /// Stable identifier.
    pub id: Uuid,
    /// Child the cash was given to.
    pub child_id: Uuid,
    /// Positive amount in minor units.
    pub amount_minor: i64,
    /// ISO 4217 code; must match the active allowance.
    pub currency: Currency,
    /// When the cash changed hands (UTC).
    pub paid_at: DateTime<Utc>,
    /// Optional parent note.
    pub note: Option<String>,
}

impl Payout {
    /// Construct a payout after validating its amount and note.
    ///
    /// The available-balance check is a separate rule: [`validate_payout`]
    /// needs the balance at `paid_at`, which the domain does not fetch.
    ///
    /// # Errors
    /// Returns [`AppError::Validation`] for a non-positive amount or a note
    /// longer than 500 characters.
    pub fn new(
        id: Uuid,
        child_id: Uuid,
        amount_minor: i64,
        currency: Currency,
        paid_at: DateTime<Utc>,
        note: Option<String>,
    ) -> Result<Self> {
        if amount_minor <= 0 {
            return Err(AppError::validation("payout amount must be positive"));
        }
        if note.as_ref().is_some_and(|n| n.len() > 500) {
            return Err(AppError::validation("payout note is too long"));
        }
        Ok(Self {
            id,
            child_id,
            amount_minor,
            currency,
            paid_at,
            note,
        })
    }
}

/// A payout MUST be positive and MUST NOT exceed the available balance at its
/// `paid_at` instant.
///
/// # Errors
/// Returns [`AppError::Validation`] with a safe message when the rule fails.
pub fn validate_payout(amount_minor: i64, available_minor: i64) -> Result<()> {
    if amount_minor <= 0 {
        return Err(AppError::validation("payout amount must be positive"));
    }
    if amount_minor > available_minor {
        return Err(AppError::validation("payout exceeds available balance"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn at() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 3, 1, 0, 0, 0).unwrap()
    }

    fn payout(amount: i64) -> Result<Payout> {
        Payout::new(
            Uuid::nil(),
            Uuid::nil(),
            amount,
            Currency::parse("USD").unwrap(),
            at(),
            None,
        )
    }

    #[test]
    fn rejects_non_positive_amounts() {
        assert!(payout(0).is_err());
        assert!(payout(-50).is_err());
        assert!(payout(50).is_ok());
    }

    #[test]
    fn accepts_amount_up_to_available_balance() {
        assert!(validate_payout(100, 100).is_ok());
        assert!(validate_payout(99, 100).is_ok());
    }

    #[test]
    fn rejects_overdraw() {
        assert!(validate_payout(101, 100).is_err());
        assert!(validate_payout(10, 0).is_err());
    }

    #[test]
    fn rejects_invalid_amount_even_when_balance_is_high() {
        assert!(validate_payout(0, 1_000).is_err());
    }

    #[test]
    fn rejects_overlong_notes() {
        assert!(Payout::new(
            Uuid::nil(),
            Uuid::nil(),
            1,
            Currency::parse("USD").unwrap(),
            at(),
            Some("x".repeat(501)),
        )
        .is_err());
    }
}
