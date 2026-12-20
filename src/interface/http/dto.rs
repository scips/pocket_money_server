//! Wire DTOs. Unknown fields are denied and all values are validated before
//! they reach an application service (ADR-0003/§9).

use chrono::{DateTime, NaiveDate, Utc};
use serde::Deserialize;
use uuid::Uuid;

use crate::application::{AllowancePatch, ChoreAction};
use crate::domain::entities::{Cadence, ChoreStatus};
use crate::shared::error::{AppError, Result};
use crate::shared::money::Currency;
use crate::shared::time::parse_instant;

/// `POST /auth/login`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoginRequest {
    /// Login email.
    pub email: String,
    /// Plaintext password.
    pub password: String,
}

impl LoginRequest {
    /// Validate shape before hitting the store.
    ///
    /// # Errors
    /// Returns a validation error for a malformed email or short password.
    pub fn validate(&self) -> Result<()> {
        let email = self.email.trim();
        if !email.contains('@') || email.len() > 254 {
            return Err(AppError::validation("a valid email is required"));
        }
        if self.password.len() < 8 {
            return Err(AppError::validation(
                "password must be at least 8 characters",
            ));
        }
        Ok(())
    }
}

/// `POST /auth/refresh`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefreshRequest {
    /// Opaque refresh token.
    pub refresh_token: String,
}

/// `POST /auth/logout`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LogoutRequest {
    /// Refresh token to revoke.
    pub refresh_token: String,
}

/// `POST /children`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateChildRequest {
    /// Display name.
    pub display_name: String,
    /// Optional avatar URL.
    pub avatar_url: Option<String>,
}

/// `POST /children/:id/allowances`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateAllowanceRequest {
    /// Amount per period in minor units.
    pub amount_minor: i64,
    /// ISO 4217 code.
    pub currency: String,
    /// `weekly` or `monthly`.
    pub cadence: String,
    /// Accrual anchor.
    pub start_date: NaiveDate,
}

impl CreateAllowanceRequest {
    /// Convert to domain values.
    ///
    /// # Errors
    /// Returns a validation error for an unknown currency or cadence.
    pub fn into_domain(self) -> Result<(i64, Currency, Cadence, NaiveDate)> {
        Ok((
            self.amount_minor,
            Currency::parse(&self.currency)?,
            parse_cadence(&self.cadence)?,
            self.start_date,
        ))
    }
}

/// `PATCH /allowances/:id`.
#[derive(Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct UpdateAllowanceRequest {
    /// New amount.
    pub amount_minor: Option<i64>,
    /// New currency.
    pub currency: Option<String>,
    /// New cadence.
    pub cadence: Option<String>,
    /// New start date.
    pub start_date: Option<NaiveDate>,
    /// New active flag.
    pub active: Option<bool>,
}

impl UpdateAllowanceRequest {
    /// Convert to a partial patch.
    ///
    /// # Errors
    /// Returns a validation error for an unknown currency or cadence.
    pub fn into_patch(self) -> Result<AllowancePatch> {
        Ok(AllowancePatch {
            amount_minor: self.amount_minor,
            currency: self
                .currency
                .map(|code| Currency::parse(&code))
                .transpose()?,
            cadence: self.cadence.as_deref().map(parse_cadence).transpose()?,
            start_date: self.start_date,
            active: self.active,
        })
    }
}

/// `POST /children/:id/payouts`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreatePayoutRequest {
    /// Positive amount in minor units.
    pub amount_minor: i64,
    /// ISO 4217 code.
    pub currency: String,
    /// When cash changed hands; defaults to now.
    pub paid_at: Option<String>,
    /// Optional note.
    pub note: Option<String>,
}

impl CreatePayoutRequest {
    /// Convert to domain values.
    ///
    /// # Errors
    /// Returns a validation error for a bad currency or timestamp.
    pub fn into_domain(
        self,
        default_at: DateTime<Utc>,
    ) -> Result<(i64, Currency, DateTime<Utc>, Option<String>)> {
        let paid_at = self
            .paid_at
            .as_deref()
            .map(parse_instant)
            .transpose()?
            .unwrap_or(default_at);
        Ok((
            self.amount_minor,
            Currency::parse(&self.currency)?,
            paid_at,
            self.note,
        ))
    }
}

/// `POST /chores`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateChoreRequest {
    /// Child id.
    pub assignee_id: Uuid,
    /// Short title.
    pub title: String,
    /// Optional details.
    pub description: Option<String>,
    /// Reward in minor units.
    pub reward_minor: i64,
    /// ISO 4217 code.
    pub currency: String,
    /// Optional due date.
    pub due_date: Option<NaiveDate>,
}

/// Parsed fields of a chore creation request.
pub type ChoreParts = (
    Uuid,
    String,
    Option<String>,
    i64,
    Currency,
    Option<NaiveDate>,
);

impl CreateChoreRequest {
    /// Convert to domain values.
    ///
    /// # Errors
    /// Returns a validation error for an unknown currency.
    pub fn into_domain(self) -> Result<ChoreParts> {
        Ok((
            self.assignee_id,
            self.title,
            self.description,
            self.reward_minor,
            Currency::parse(&self.currency)?,
            self.due_date,
        ))
    }
}

/// `PATCH /chores/:id`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateChoreRequest {
    /// `claim`, `approve`, or `pay`.
    pub action: String,
}

impl UpdateChoreRequest {
    /// Parse the action.
    ///
    /// # Errors
    /// Returns a validation error for an unknown action.
    pub fn into_action(&self) -> Result<ChoreAction> {
        ChoreAction::parse(&self.action)
            .ok_or_else(|| AppError::validation("action must be claim, approve, or pay"))
    }
}

/// Query string for `GET /chores`.
#[derive(Debug, Deserialize)]
pub struct ChoreQuery {
    /// Restrict to one child.
    pub child_id: Option<Uuid>,
    /// Restrict to one status.
    pub status: Option<String>,
}

impl ChoreQuery {
    /// Parse the status filter.
    ///
    /// # Errors
    /// Returns a validation error for an unknown status.
    pub fn status(&self) -> Result<Option<ChoreStatus>> {
        self.status
            .as_deref()
            .map(|raw| {
                ChoreStatus::parse(raw).ok_or_else(|| AppError::validation("unknown chore status"))
            })
            .transpose()
    }
}

/// Query string for `GET /children/:id/balance`.
#[derive(Debug, Deserialize)]
pub struct BalanceQuery {
    /// UTC date to evaluate at; defaults to today.
    pub as_of: Option<NaiveDate>,
}

fn parse_cadence(raw: &str) -> Result<Cadence> {
    Cadence::parse(raw).ok_or_else(|| AppError::validation("cadence must be weekly or monthly"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deny_unknown_fields_rejects_extra_input() {
        let json = r#"{"email":"a@b.test","password":"longenough","role":"admin"}"#;
        assert!(serde_json::from_str::<LoginRequest>(json).is_err());
    }

    #[test]
    fn login_validates_shape() {
        assert!(serde_json::from_str::<LoginRequest>(
            r#"{"email":"a@b.test","password":"12345678"}"#
        )
        .unwrap()
        .validate()
        .is_ok());
        assert!(
            serde_json::from_str::<LoginRequest>(r#"{"email":"nope","password":"12345678"}"#)
                .unwrap()
                .validate()
                .is_err()
        );
    }

    #[test]
    fn chore_action_parses() {
        let dto = UpdateChoreRequest {
            action: "claim".to_owned(),
        };
        assert_eq!(dto.into_action().unwrap(), ChoreAction::Claim);
        let bad = UpdateChoreRequest {
            action: "reset".to_owned(),
        };
        assert!(bad.into_action().is_err());
    }
}
