//! HS256 JWT issuer/verifier (ADR-0003, RFC 7519).

use chrono::{DateTime, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::application::ports::{Claims, TokenKind, TokenService};
use crate::domain::entities::{Role, User};
use crate::shared::error::{AppError, Result};

/// Signed claims on the wire.
#[derive(Debug, Serialize, Deserialize)]
struct WireClaims {
    sub: Uuid,
    fam: Uuid,
    role: String,
    typ: String,
    exp: i64,
    iat: i64,
    jti: Uuid,
}

/// Stateless JWT service backed by the configured HMAC key.
pub struct JwtService {
    secret: Vec<u8>,
}

impl JwtService {
    /// Construct with the raw signing secret.
    #[must_use]
    pub fn new(secret: Vec<u8>) -> Self {
        Self { secret }
    }
}

impl TokenService for JwtService {
    fn issue(&self, user: &User, kind: TokenKind, ttl_secs: u64) -> Result<String> {
        let issued_at = Utc::now().timestamp();
        let expires_at = issued_at
            .checked_add(i64::try_from(ttl_secs).unwrap_or(i64::MAX))
            .unwrap_or(i64::MAX);
        let claims = WireClaims {
            sub: user.id,
            fam: user.family_id,
            role: user.role.as_str().to_owned(),
            typ: token_kind_str(kind).to_owned(),
            exp: expires_at,
            iat: issued_at,
            jti: Uuid::new_v4(),
        };
        jsonwebtoken::encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &EncodingKey::from_secret(&self.secret),
        )
        .map_err(|error| AppError::Internal(format!("token signing failed: {error}")))
    }

    fn verify(&self, token: &str) -> Result<Claims> {
        let data = jsonwebtoken::decode::<WireClaims>(
            token,
            &DecodingKey::from_secret(&self.secret),
            &Validation::new(Algorithm::HS256),
        )
        .map_err(|_| AppError::Unauthorized("invalid token".to_owned()))?;
        let wire = data.claims;
        let role = Role::parse(&wire.role)
            .ok_or_else(|| AppError::Unauthorized("invalid token role".to_owned()))?;
        let kind = match wire.typ.as_str() {
            "access" => TokenKind::Access,
            "refresh" => TokenKind::Refresh,
            _ => return Err(AppError::Unauthorized("invalid token kind".to_owned())),
        };
        Ok(Claims {
            user_id: wire.sub,
            family_id: wire.fam,
            role,
            kind,
            expires_at: DateTime::from_timestamp(wire.exp, 0)
                .ok_or_else(|| AppError::Unauthorized("invalid token expiry".to_owned()))?,
            jti: wire.jti,
        })
    }
}

const fn token_kind_str(kind: TokenKind) -> &'static str {
    match kind {
        TokenKind::Access => "access",
        TokenKind::Refresh => "refresh",
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn user() -> User {
        User {
            id: Uuid::new_v4(),
            family_id: Uuid::new_v4(),
            email: "parent@example.test".to_owned(),
            password_hash: "hash".to_owned(),
            role: Role::Parent,
            display_name: "Parent".to_owned(),
        }
    }

    #[test]
    fn issues_and_verifies_access_tokens() {
        let service = JwtService::new(vec![7; 32]);
        let user = user();
        let token = service.issue(&user, TokenKind::Access, 900).unwrap();
        let claims = service.verify(&token).unwrap();
        assert_eq!(claims.user_id, user.id);
        assert_eq!(claims.kind, TokenKind::Access);
        assert_eq!(claims.role, Role::Parent);
        assert!(claims.expires_at > Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap());
    }

    #[test]
    fn rejects_wrong_signature_and_malformed_tokens() {
        let service = JwtService::new(vec![7; 32]);
        let token = service.issue(&user(), TokenKind::Refresh, 900).unwrap();
        assert!(service.verify(&token).is_ok());
        assert!(service.verify("not-a-jwt").is_err());
        let other = JwtService::new(vec![9; 32]);
        assert!(other.verify(&token).is_err());
    }

    #[test]
    fn access_and_refresh_tokens_are_distinguishable() {
        let service = JwtService::new(vec![7; 32]);
        let access = service.issue(&user(), TokenKind::Access, 900).unwrap();
        let refresh = service.issue(&user(), TokenKind::Refresh, 900).unwrap();
        assert_eq!(service.verify(&access).unwrap().kind, TokenKind::Access);
        assert_eq!(service.verify(&refresh).unwrap().kind, TokenKind::Refresh);
    }
}
