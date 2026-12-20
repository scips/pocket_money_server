//! Refresh-token record. Only a hash is stored; the raw token is shown once.

use chrono::{DateTime, Utc};
use uuid::Uuid;

/// A hashed refresh token usable until `expires_at` and not revoked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefreshTokenRecord {
    /// Stable identifier.
    pub id: Uuid,
    /// User the token belongs to.
    pub user_id: Uuid,
    /// SHA-256 hash of the raw token (never the raw value).
    pub token_hash: String,
    /// Expiry instant (UTC).
    pub expires_at: DateTime<Utc>,
    /// Revocation instant (UTC), if logged out.
    pub revoked_at: Option<DateTime<Utc>>,
}

impl RefreshTokenRecord {
    /// Whether the token is still usable at `now`.
    #[must_use]
    pub fn is_valid_at(&self, now: DateTime<Utc>) -> bool {
        self.revoked_at.is_none() && self.expires_at > now
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    #[test]
    fn validity_checks_revocation_and_expiry() {
        let at = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
        let mut token = RefreshTokenRecord {
            id: Uuid::nil(),
            user_id: Uuid::nil(),
            token_hash: "hash".to_owned(),
            expires_at: Utc.with_ymd_and_hms(2026, 2, 1, 0, 0, 0).unwrap(),
            revoked_at: None,
        };
        assert!(token.is_valid_at(at));
        token.revoked_at = Some(at);
        assert!(!token.is_valid_at(at));
        token.revoked_at = None;
        assert!(!token.is_valid_at(token.expires_at));
    }
}
