//! A child in a family — a mirror of the client's `ChildProfile`.

use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::shared::error::{AppError, Result};

/// A child whose allowance and chores are tracked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Child {
    /// Stable identifier.
    pub id: Uuid,
    /// Owning family.
    pub family_id: Uuid,
    /// Display name shown to the family.
    pub display_name: String,
    /// Optional avatar URL.
    pub avatar_url: Option<String>,
    /// Creation instant (UTC).
    pub created_at: DateTime<Utc>,
    /// Last-update instant (UTC).
    pub updated_at: DateTime<Utc>,
    /// Optimistic-concurrency version, starting at 1.
    pub version: u32,
}

impl Child {
    /// Validate and construct a new child.
    ///
    /// # Errors
    /// Returns [`AppError::Validation`] for an empty or over-long name.
    pub fn new(
        id: Uuid,
        family_id: Uuid,
        display_name: String,
        avatar_url: Option<String>,
        now: DateTime<Utc>,
    ) -> Result<Self> {
        let len = display_name.trim().len();
        if !(1..=120).contains(&len) {
            return Err(AppError::validation(
                "display name must be 1-120 characters",
            ));
        }
        Ok(Self {
            id,
            family_id,
            display_name,
            avatar_url,
            created_at: now,
            updated_at: now,
            version: 1,
        })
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

#[cfg(test)]
mod tests {
    use chrono::TimeZone;
    use uuid::Uuid;

    use super::*;

    fn child(name: &str) -> Result<Child> {
        Child::new(
            Uuid::nil(),
            Uuid::nil(),
            name.to_owned(),
            None,
            Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap(),
        )
    }

    #[test]
    fn rejects_empty_and_long_names() {
        assert!(child("").is_err());
        assert!(child(&"x".repeat(121)).is_err());
        assert!(child("Ada").is_ok());
    }

    #[test]
    fn bump_increments_version_and_timestamp() {
        let now = Utc.with_ymd_and_hms(2026, 6, 1, 0, 0, 0).unwrap();
        let bumped = child("Ada").unwrap().bumped(now);
        assert_eq!(bumped.version, 2);
        assert_eq!(bumped.updated_at, now);
    }
}
