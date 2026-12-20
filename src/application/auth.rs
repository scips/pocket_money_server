//! Authentication use-cases: login, refresh, logout, and access-token checks.

use std::sync::Arc;

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::application::ports::{PasswordHasher, Principal, TokenKind, TokenService};
use crate::domain::entities::RefreshTokenRecord;
use crate::domain::repositories::{RefreshTokenRepository, UserRepository};
use crate::shared::clock::Clock;
use crate::shared::error::{AppError, Result};

/// Tokens returned by a successful login.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TokenPair {
    /// Short-lived Bearer token.
    pub access_token: String,
    /// Long-lived token for `/auth/refresh`.
    pub refresh_token: String,
    /// Always `Bearer`.
    pub token_type: &'static str,
    /// Access-token lifetime in seconds.
    pub expires_in: u64,
}

/// A refreshed access token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AccessToken {
    /// Short-lived Bearer token.
    pub access_token: String,
    /// Always `Bearer`.
    pub token_type: &'static str,
    /// Access-token lifetime in seconds.
    pub expires_in: u64,
}

/// Authentication use-cases.
#[derive(Clone)]
pub struct AuthService {
    users: Arc<dyn UserRepository>,
    refresh_tokens: Arc<dyn RefreshTokenRepository>,
    hasher: Arc<dyn PasswordHasher>,
    tokens: Arc<dyn TokenService>,
    clock: Arc<dyn Clock>,
    access_ttl_secs: u64,
    refresh_ttl_secs: u64,
}

impl AuthService {
    /// Construct the service.
    #[must_use]
    pub fn new(
        users: Arc<dyn UserRepository>,
        refresh_tokens: Arc<dyn RefreshTokenRepository>,
        hasher: Arc<dyn PasswordHasher>,
        tokens: Arc<dyn TokenService>,
        clock: Arc<dyn Clock>,
        access_ttl_secs: u64,
        refresh_ttl_secs: u64,
    ) -> Self {
        Self {
            users,
            refresh_tokens,
            hasher,
            tokens,
            clock,
            access_ttl_secs,
            refresh_ttl_secs,
        }
    }

    /// Validate a Bearer access token and return the caller's identity.
    ///
    /// # Errors
    /// Returns an unauthorized error for a missing, expired, or non-access
    /// token.
    pub fn authenticate(&self, token: &str) -> Result<Principal> {
        let claims = self.tokens.verify(token)?;
        if claims.kind != TokenKind::Access || claims.expires_at <= self.clock.now() {
            return Err(AppError::Unauthorized("invalid access token".to_owned()));
        }
        Ok(Principal {
            user_id: claims.user_id,
            family_id: claims.family_id,
            role: claims.role,
        })
    }

    /// Verify credentials and issue a token pair.
    ///
    /// # Errors
    /// Returns an unauthorized error for unknown email or bad password.
    pub async fn login(&self, email: &str, password: &str) -> Result<TokenPair> {
        let email = email.trim().to_lowercase();
        let user = self
            .users
            .find_by_email(&email)
            .await?
            .ok_or_else(|| AppError::Unauthorized("invalid credentials".to_owned()))?;
        if !self.hasher.verify(password, &user.password_hash).await? {
            return Err(AppError::Unauthorized("invalid credentials".to_owned()));
        }

        let access_token = self
            .tokens
            .issue(&user, TokenKind::Access, self.access_ttl_secs)?;
        let refresh_token = self
            .tokens
            .issue(&user, TokenKind::Refresh, self.refresh_ttl_secs)?;
        // Re-verify our own token to obtain the jti and expiry that were minted.
        let claims = self.tokens.verify(&refresh_token)?;
        self.refresh_tokens
            .insert(&RefreshTokenRecord {
                id: claims.jti,
                user_id: user.id,
                token_hash: Self::hash_token(&refresh_token),
                expires_at: claims.expires_at,
                revoked_at: None,
            })
            .await?;

        Ok(TokenPair {
            access_token,
            refresh_token,
            token_type: "Bearer",
            expires_in: self.access_ttl_secs,
        })
    }

    /// Exchange a valid refresh token for a new access token.
    ///
    /// # Errors
    /// Returns an unauthorized error when the token is invalid, wrong kind,
    /// expired, revoked, or its user no longer matches the claims.
    pub async fn refresh(&self, raw_token: &str) -> Result<AccessToken> {
        let claims = self.tokens.verify(raw_token)?;
        if claims.kind != TokenKind::Refresh || claims.expires_at <= self.clock.now() {
            return Err(AppError::Unauthorized("invalid refresh token".to_owned()));
        }
        let token_hash = Self::hash_token(raw_token);
        let record = self
            .refresh_tokens
            .find_by_hash(&token_hash)
            .await?
            .ok_or_else(|| AppError::Unauthorized("unknown refresh token".to_owned()))?;
        if !record.is_valid_at(self.clock.now()) {
            return Err(AppError::Unauthorized(
                "refresh token is no longer valid".to_owned(),
            ));
        }
        let user = self.users.get(claims.user_id).await?;
        if user.family_id != claims.family_id || user.role != claims.role {
            return Err(AppError::Unauthorized("token claims changed".to_owned()));
        }
        let access_token = self
            .tokens
            .issue(&user, TokenKind::Access, self.access_ttl_secs)?;
        Ok(AccessToken {
            access_token,
            token_type: "Bearer",
            expires_in: self.access_ttl_secs,
        })
    }

    /// Revoke a refresh token. Idempotent.
    ///
    /// # Errors
    /// Returns an internal error if the store fails.
    pub async fn logout(&self, raw_token: &str) -> Result<()> {
        self.refresh_tokens
            .revoke(&Self::hash_token(raw_token))
            .await
    }

    /// Hash a raw refresh token for storage. The raw value is never persisted.
    fn hash_token(raw: &str) -> String {
        format!("{:x}", Sha256::digest(raw.as_bytes()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashing_is_stable_and_one_way() {
        let hash = AuthService::hash_token("a-refresh-token");
        assert_eq!(hash, AuthService::hash_token("a-refresh-token"));
        assert_ne!(hash, AuthService::hash_token("another-token"));
        assert!(!hash.contains("refresh"));
        assert_eq!(hash.len(), 64);
    }
}
