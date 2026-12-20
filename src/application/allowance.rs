//! Allowance and derived-balance use-cases.

use std::sync::Arc;

use chrono::NaiveDate;
use serde::Serialize;
use uuid::Uuid;

use crate::domain::entities::{accrued_minor, Allowance, Cadence};
use crate::domain::repositories::{AllowanceRepository, ChildRepository, PayoutRepository};
use crate::shared::clock::Clock;
use crate::shared::error::Result;
use crate::shared::money::Currency;
use crate::shared::time::end_of_day;

/// Derived balance for a child on a UTC date.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Balance {
    /// Child the balance belongs to.
    pub child_id: Uuid,
    /// Date the balance is evaluated at.
    pub as_of: NaiveDate,
    /// Accrued minor units from whole periods.
    pub accrued_minor: i64,
    /// Payouts made up to and including `as_of`.
    pub paid_out_minor: i64,
    /// `accrued - paid_out`, floored at zero for display.
    pub available_minor: i64,
    /// Currency of the active allowance, or `USD` when none is configured.
    pub currency: Currency,
}

/// Partial update of an allowance; `None` means "leave unchanged".
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AllowancePatch {
    /// New amount per period.
    pub amount_minor: Option<i64>,
    /// New ISO 4217 code.
    pub currency: Option<Currency>,
    /// New cadence.
    pub cadence: Option<Cadence>,
    /// New accrual anchor.
    pub start_date: Option<NaiveDate>,
    /// Whether the allowance is active.
    pub active: Option<bool>,
}

/// Allowance use-cases.
#[derive(Clone)]
pub struct AllowanceService {
    allowances: Arc<dyn AllowanceRepository>,
    children: Arc<dyn ChildRepository>,
    payouts: Arc<dyn PayoutRepository>,
    clock: Arc<dyn Clock>,
}

impl AllowanceService {
    /// Construct the service.
    #[must_use]
    pub fn new(
        allowances: Arc<dyn AllowanceRepository>,
        children: Arc<dyn ChildRepository>,
        payouts: Arc<dyn PayoutRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            allowances,
            children,
            payouts,
            clock,
        }
    }

    /// Get one allowance.
    ///
    /// # Errors
    /// Returns a not-found or repository error.
    pub async fn get(&self, id: Uuid) -> Result<Allowance> {
        self.allowances.get(id).await
    }

    /// List every allowance for a child.
    ///
    /// # Errors
    /// Returns a repository error if the store fails.
    pub async fn list(&self, child_id: Uuid) -> Result<Vec<Allowance>> {
        self.allowances.list_by_child(child_id).await
    }

    /// Define a new active allowance, deactivating the previous one.
    ///
    /// # Errors
    /// Returns validation or repository errors.
    pub async fn define(
        &self,
        child_id: Uuid,
        amount_minor: i64,
        currency: Currency,
        cadence: Cadence,
        start_date: NaiveDate,
    ) -> Result<Allowance> {
        self.children.get(child_id).await?;
        let allowance = Allowance::new(
            Uuid::new_v4(),
            child_id,
            amount_minor,
            currency,
            cadence,
            start_date,
            self.clock.now(),
        )?;
        self.allowances.insert(&allowance).await
    }

    /// Patch an allowance, requiring a matching version.
    ///
    /// # Errors
    /// Returns not-found, validation, or conflict errors.
    pub async fn update(
        &self,
        id: Uuid,
        patch: AllowancePatch,
        expected_version: u32,
    ) -> Result<Allowance> {
        let current = self.allowances.get(id).await?;
        let mut updated = Allowance {
            amount_minor: patch.amount_minor.unwrap_or(current.amount_minor),
            currency: patch.currency.unwrap_or_else(|| current.currency.clone()),
            cadence: patch.cadence.unwrap_or(current.cadence),
            start_date: patch.start_date.unwrap_or(current.start_date),
            active: patch.active.unwrap_or(current.active),
            ..current
        };
        if updated.amount_minor < 0 {
            return Err(crate::shared::error::AppError::validation(
                "allowance amount must be non-negative",
            ));
        }
        updated = updated.bumped(self.clock.now());
        self.allowances.update(&updated, expected_version).await
    }

    /// Derive the balance for a child as of a UTC date.
    ///
    /// # Errors
    /// Returns a repository error if the store fails.
    pub async fn balance(&self, child_id: Uuid, as_of: NaiveDate) -> Result<Balance> {
        self.children.get(child_id).await?;
        let allowance = self.allowances.active_for_child(child_id).await?;
        let (accrued, currency) = match allowance {
            Some(a) => (accrued_minor(&a, as_of), a.currency),
            None => (0, Currency::parse("USD")?),
        };
        let paid_out = self
            .payouts
            .sum_through(child_id, end_of_day(as_of))
            .await?;
        Ok(Balance {
            child_id,
            as_of,
            accrued_minor: accrued,
            paid_out_minor: paid_out,
            available_minor: accrued.saturating_sub(paid_out),
            currency,
        })
    }

    /// Today's UTC date from the injected clock.
    #[must_use]
    pub fn today(&self) -> chrono::NaiveDate {
        self.clock.now().date_naive()
    }
}
