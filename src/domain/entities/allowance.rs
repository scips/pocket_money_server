//! Allowance entity and pure whole-period accrual rules (ADR-0011).

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::shared::error::{AppError, Result};
use crate::shared::money::Currency;

/// How often an allowance accrues.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Cadence {
    /// Every seven days from the start date.
    Weekly,
    /// On each calendar anniversary of the start date.
    Monthly,
}

impl Cadence {
    /// Stable API value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Weekly => "weekly",
            Self::Monthly => "monthly",
        }
    }

    /// Parse an API value.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "weekly" => Some(Self::Weekly),
            "monthly" => Some(Self::Monthly),
            _ => None,
        }
    }
}

/// A parent-defined allowance for one child.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Allowance {
    /// Stable identifier.
    pub id: Uuid,
    /// Child receiving the allowance.
    pub child_id: Uuid,
    /// Amount accrued per period, in minor units.
    pub amount_minor: i64,
    /// ISO 4217 code.
    pub currency: Currency,
    /// Accrual frequency.
    pub cadence: Cadence,
    /// First accrual anchor; no accrual before this date.
    pub start_date: NaiveDate,
    /// Whether this is the child's active allowance.
    pub active: bool,
    /// Creation instant (UTC).
    pub created_at: DateTime<Utc>,
    /// Last-update instant (UTC).
    pub updated_at: DateTime<Utc>,
    /// Optimistic-concurrency version, starting at 1.
    pub version: u32,
}

impl Allowance {
    /// Validate and construct an allowance.
    ///
    /// # Errors
    /// Returns [`AppError::Validation`] for a negative amount.
    pub fn new(
        id: Uuid,
        child_id: Uuid,
        amount_minor: i64,
        currency: Currency,
        cadence: Cadence,
        start_date: NaiveDate,
        now: DateTime<Utc>,
    ) -> Result<Self> {
        if amount_minor < 0 {
            return Err(AppError::validation(
                "allowance amount must be non-negative",
            ));
        }
        Ok(Self {
            id,
            child_id,
            amount_minor,
            currency,
            cadence,
            start_date,
            active: true,
            created_at: now,
            updated_at: now,
            version: 1,
        })
    }

    /// Accrued minor units as of a UTC date.
    #[must_use]
    pub fn accrued_minor(&self, as_of: NaiveDate) -> i64 {
        accrued_minor(self, as_of)
    }

    /// Return a copy with `version` incremented and `updated_at` set to `now`.
    #[must_use]
    pub fn bumped(&self, now: DateTime<Utc>) -> Self {
        Self {
            updated_at: now,
            version: self.version + 1,
            ..self.clone()
        }
    }
}

/// Whole periods elapsed from `start` through `as_of` (inclusive).
///
/// Weekly is `floor(days / 7)`. Monthly counts whole calendar anniversaries,
/// clamping the day to the last day of short months. There is no proration and
/// the result is zero before `start`.
#[must_use]
pub fn accrued_installments(start: NaiveDate, cadence: Cadence, as_of: NaiveDate) -> u32 {
    if as_of < start {
        return 0;
    }
    match cadence {
        Cadence::Weekly => {
            let days = as_of.signed_duration_since(start).num_days();
            u32::try_from(days.max(0) / 7).unwrap_or(u32::MAX)
        }
        Cadence::Monthly => {
            let months = (as_of.year() - start.year()) * 12
                + i32::try_from(as_of.month()).unwrap_or(12)
                - i32::try_from(start.month()).unwrap_or(12);
            if months <= 0 {
                return 0;
            }
            let (year, month) = add_months(start.year(), start.month(), months);
            let day = start.day().min(days_in_month(year, month));
            let anniversary_is_due =
                (year, month, day) <= (as_of.year(), as_of.month(), as_of.day());
            (if anniversary_is_due {
                months
            } else {
                months - 1
            })
            .try_into()
            .unwrap_or(u32::MAX)
        }
    }
}

/// Accrued minor units, saturating on overflow.
#[must_use]
pub fn accrued_minor(allowance: &Allowance, as_of: NaiveDate) -> i64 {
    i64::from(accrued_installments(
        allowance.start_date,
        allowance.cadence,
        as_of,
    ))
    .saturating_mul(allowance.amount_minor)
}

fn add_months(year: i32, month: u32, months: i32) -> (i32, u32) {
    let total = year * 12 + i32::try_from(month).unwrap_or(12) - 1 + months;
    (
        total.div_euclid(12),
        u32::try_from(total.rem_euclid(12)).unwrap_or(0) + 1,
    )
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 0,
    }
}

fn is_leap(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn weekly_counts_whole_seven_day_periods() {
        let start = date(2026, 1, 1);
        assert_eq!(
            accrued_installments(start, Cadence::Weekly, date(2025, 12, 31)),
            0
        );
        assert_eq!(accrued_installments(start, Cadence::Weekly, start), 0);
        assert_eq!(
            accrued_installments(start, Cadence::Weekly, date(2026, 1, 7)),
            0
        );
        assert_eq!(
            accrued_installments(start, Cadence::Weekly, date(2026, 1, 8)),
            1
        );
        assert_eq!(
            accrued_installments(start, Cadence::Weekly, date(2026, 1, 14)),
            1
        );
        assert_eq!(
            accrued_installments(start, Cadence::Weekly, date(2026, 1, 15)),
            2
        );
    }

    #[test]
    fn monthly_counts_whole_anniversaries() {
        let start = date(2026, 1, 15);
        assert_eq!(
            accrued_installments(start, Cadence::Monthly, date(2026, 2, 14)),
            0
        );
        assert_eq!(
            accrued_installments(start, Cadence::Monthly, date(2026, 2, 15)),
            1
        );
        assert_eq!(
            accrued_installments(start, Cadence::Monthly, date(2026, 4, 14)),
            2
        );
        assert_eq!(
            accrued_installments(start, Cadence::Monthly, date(2026, 4, 15)),
            3
        );
    }

    #[test]
    fn monthly_clamps_to_last_day_of_short_months() {
        let start = date(2026, 1, 31);
        assert_eq!(
            accrued_installments(start, Cadence::Monthly, date(2026, 2, 27)),
            0
        );
        assert_eq!(
            accrued_installments(start, Cadence::Monthly, date(2026, 2, 28)),
            1
        );
        assert_eq!(
            accrued_installments(start, Cadence::Monthly, date(2026, 3, 30)),
            1
        );
        assert_eq!(
            accrued_installments(start, Cadence::Monthly, date(2026, 3, 31)),
            2
        );
        assert_eq!(
            accrued_installments(start, Cadence::Monthly, date(2026, 4, 30)),
            3
        );
    }

    #[test]
    fn monthly_handles_leap_february() {
        let start = date(2024, 1, 31);
        assert_eq!(
            accrued_installments(start, Cadence::Monthly, date(2024, 2, 28)),
            0
        );
        assert_eq!(
            accrued_installments(start, Cadence::Monthly, date(2024, 2, 29)),
            1
        );
    }

    #[test]
    fn accrued_minor_multiplies_installments() {
        let allowance = Allowance::new(
            Uuid::nil(),
            Uuid::nil(),
            250,
            Currency::parse("USD").unwrap(),
            Cadence::Weekly,
            date(2026, 1, 1),
            Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap(),
        )
        .unwrap();
        assert_eq!(allowance.accrued_minor(date(2026, 1, 15)), 500);
        assert_eq!(allowance.accrued_minor(date(2025, 12, 1)), 0);
    }

    #[test]
    fn constructor_rejects_negative_amount() {
        assert!(Allowance::new(
            Uuid::nil(),
            Uuid::nil(),
            -1,
            Currency::parse("USD").unwrap(),
            Cadence::Weekly,
            date(2026, 1, 1),
            Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap(),
        )
        .is_err());
    }

    #[test]
    fn cadence_values_round_trip() {
        assert_eq!(
            Cadence::parse(Cadence::Weekly.as_str()),
            Some(Cadence::Weekly)
        );
        assert_eq!(
            Cadence::parse(Cadence::Monthly.as_str()),
            Some(Cadence::Monthly)
        );
        assert_eq!(Cadence::parse("daily"), None);
    }
}
