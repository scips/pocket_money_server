//! Payout use-cases, including the no-overdraw rule (ADR-0011).

use std::sync::Arc;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::entities::{validate_payout, LedgerEntry, LedgerType, Payout};
use crate::domain::repositories::{AllowanceRepository, PayoutRepository};
use crate::shared::clock::Clock;
use crate::shared::error::{AppError, Result};
use crate::shared::money::Currency;
use crate::shared::time::end_of_day;

/// Payout use-cases.
#[derive(Clone)]
pub struct PayoutService {
    payouts: Arc<dyn PayoutRepository>,
    allowances: Arc<dyn AllowanceRepository>,
    clock: Arc<dyn Clock>,
}

impl PayoutService {
    /// Construct the service.
    #[must_use]
    pub fn new(
        payouts: Arc<dyn PayoutRepository>,
        allowances: Arc<dyn AllowanceRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            payouts,
            allowances,
            clock,
        }
    }

    /// Current UTC instant from the injected clock.
    #[must_use]
    pub fn now(&self) -> DateTime<Utc> {
        self.clock.now()
    }

    /// List payouts for a child, oldest first.
    ///
    /// # Errors
    /// Returns a repository error if the store fails.
    pub async fn list(&self, child_id: Uuid) -> Result<Vec<Payout>> {
        self.payouts.list_by_child(child_id).await
    }

    /// Record a payout and its ledger entry in one transaction.
    ///
    /// The amount MUST be positive, the currency MUST match the active
    /// allowance, and the amount MUST NOT exceed the available balance at
    /// `paid_at`.
    ///
    /// # Errors
    /// Returns validation, not-found, or repository errors.
    pub async fn record(
        &self,
        child_id: Uuid,
        amount_minor: i64,
        currency: Currency,
        paid_at: DateTime<Utc>,
        note: Option<String>,
    ) -> Result<Payout> {
        let allowance = self
            .allowances
            .active_for_child(child_id)
            .await?
            .ok_or_else(|| AppError::validation("child has no active allowance"))?;
        if allowance.currency != currency {
            return Err(AppError::validation(
                "payout currency must match the allowance",
            ));
        }

        let as_of = paid_at.date_naive();
        let accrued = allowance.accrued_minor(as_of);
        let paid_out = self
            .payouts
            .sum_through(child_id, end_of_day(as_of))
            .await?;
        validate_payout(amount_minor, accrued.saturating_sub(paid_out))?;

        let payout = Payout::new(
            Uuid::new_v4(),
            child_id,
            amount_minor,
            allowance.currency.clone(),
            paid_at,
            note,
        )?;
        let entry = LedgerEntry::new(
            Uuid::new_v4(),
            child_id,
            LedgerType::Adjustment,
            -amount_minor,
            allowance.currency,
            payout.id,
            self.clock.now(),
        );
        self.payouts.insert_with_ledger(&payout, &entry).await
    }
}
