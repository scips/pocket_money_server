//! Append-only ledger entries. Balance is always derived from entries, never
//! stored (client §7).

use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::shared::money::Currency;

/// What caused a ledger entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LedgerType {
    /// Allowance accrual.
    Allowance,
    /// Chore reward.
    Chore,
    /// Manual adjustment or payout.
    Adjustment,
}

impl LedgerType {
    /// Stable API value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Allowance => "allowance",
            Self::Chore => "chore",
            Self::Adjustment => "adjustment",
        }
    }
}

/// An immutable record of money moving into or out of a child's balance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LedgerEntry {
    /// Stable identifier.
    pub id: Uuid,
    /// Child the entry belongs to.
    pub child_id: Uuid,
    /// Reason for the entry.
    #[serde(rename = "type")]
    pub entry_type: LedgerType,
    /// Signed amount in minor units.
    pub amount_minor: i64,
    /// ISO 4217 code.
    pub currency: Currency,
    /// Id of the entity that caused this entry.
    pub reference_id: Uuid,
    /// Creation instant (UTC).
    pub created_at: DateTime<Utc>,
}

impl LedgerEntry {
    /// Construct an entry.
    #[must_use]
    pub const fn new(
        id: Uuid,
        child_id: Uuid,
        entry_type: LedgerType,
        amount_minor: i64,
        currency: Currency,
        reference_id: Uuid,
        created_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            child_id,
            entry_type,
            amount_minor,
            currency,
            reference_id,
            created_at,
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    #[test]
    fn ledger_type_values_are_stable() {
        assert_eq!(LedgerType::Allowance.as_str(), "allowance");
        assert_eq!(LedgerType::Chore.as_str(), "chore");
        assert_eq!(LedgerType::Adjustment.as_str(), "adjustment");
    }

    #[test]
    fn entry_can_have_a_negative_amount() {
        let entry = LedgerEntry::new(
            Uuid::nil(),
            Uuid::nil(),
            LedgerType::Adjustment,
            -100,
            Currency::parse("USD").unwrap(),
            Uuid::nil(),
            Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap(),
        );
        assert_eq!(entry.amount_minor, -100);
    }
}
