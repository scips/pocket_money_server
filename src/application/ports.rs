//! Ports implemented by infrastructure and consumed by application services.

use std::sync::Arc;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{
    AllowanceService, AuthService, ChildService, ChoreService, LedgerService, PayoutService,
};
use crate::domain::entities::{Role, User};
use crate::domain::repositories::{
    AllowanceRepository, ChildRepository, ChoreRepository, LedgerRepository, PayoutRepository,
    RefreshTokenRepository, UserRepository,
};
use crate::shared::clock::Clock;
use crate::shared::error::Result;

/// Whether a token grants API access or may be exchanged for access.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    /// Short-lived Bearer token.
    Access,
    /// Long-lived token used only at `/auth/refresh`.
    Refresh,
}

/// Validated JWT claims, always checked against the clock before use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claims {
    /// User id (`sub`).
    pub user_id: Uuid,
    /// Family id.
    pub family_id: Uuid,
    /// Permission scope.
    pub role: Role,
    /// Token purpose.
    pub kind: TokenKind,
    /// Expiry instant (UTC).
    pub expires_at: DateTime<Utc>,
    /// Unique token id.
    pub jti: Uuid,
}

/// Identity extracted from a validated access token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Principal {
    /// Authenticated user id.
    pub user_id: Uuid,
    /// Family the user may access.
    pub family_id: Uuid,
    /// Permission scope.
    pub role: Role,
}

/// Password hashing port (Argon2id in production).
#[async_trait]
pub trait PasswordHasher: Send + Sync {
    /// Hash a plaintext password.
    async fn hash(&self, password: &str) -> Result<String>;
    /// Verify a plaintext password against a stored hash.
    async fn verify(&self, password: &str, hash: &str) -> Result<bool>;
}

/// JWT signing and verification port (HS256 in production).
pub trait TokenService: Send + Sync {
    /// Sign a token for `user` with the given lifetime.
    ///
    /// # Errors
    /// Returns an internal error if signing fails.
    fn issue(&self, user: &User, kind: TokenKind, ttl_secs: u64) -> Result<String>;
    /// Verify signature and parse claims. Expiry is checked by the caller.
    ///
    /// # Errors
    /// Returns an unauthorized error for an invalid or malformed token.
    fn verify(&self, token: &str) -> Result<Claims>;
}

/// All collaborators needed to build the service graph.
#[derive(Clone)]
pub struct Dependencies {
    /// User store.
    pub users: Arc<dyn UserRepository>,
    /// Refresh-token store.
    pub refresh_tokens: Arc<dyn RefreshTokenRepository>,
    /// Child store.
    pub children: Arc<dyn ChildRepository>,
    /// Allowance store.
    pub allowances: Arc<dyn AllowanceRepository>,
    /// Payout store.
    pub payouts: Arc<dyn PayoutRepository>,
    /// Chore store.
    pub chores: Arc<dyn ChoreRepository>,
    /// Ledger store.
    pub ledger: Arc<dyn LedgerRepository>,
    /// Password hasher.
    pub hasher: Arc<dyn PasswordHasher>,
    /// JWT issuer/verifier.
    pub tokens: Arc<dyn TokenService>,
    /// Injected clock.
    pub clock: Arc<dyn Clock>,
    /// Access-token lifetime in seconds.
    pub access_ttl_secs: u64,
    /// Refresh-token lifetime in seconds.
    pub refresh_ttl_secs: u64,
}

/// The complete set of use-cases, injected into the HTTP layer.
#[derive(Clone)]
pub struct Services {
    /// Authentication use-cases.
    pub auth: Arc<AuthService>,
    /// Child use-cases.
    pub children: Arc<ChildService>,
    /// Allowance and balance use-cases.
    pub allowances: Arc<AllowanceService>,
    /// Payout use-cases.
    pub payouts: Arc<PayoutService>,
    /// Chore use-cases.
    pub chores: Arc<ChoreService>,
    /// Ledger use-cases.
    pub ledger: Arc<LedgerService>,
}

impl Services {
    /// Wire every service from the injected dependencies.
    #[must_use]
    pub fn new(deps: &Dependencies) -> Self {
        let children = Arc::new(ChildService::new(deps.children.clone(), deps.clock.clone()));
        let allowances = Arc::new(AllowanceService::new(
            deps.allowances.clone(),
            deps.children.clone(),
            deps.payouts.clone(),
            deps.clock.clone(),
        ));
        let payouts = Arc::new(PayoutService::new(
            deps.payouts.clone(),
            deps.allowances.clone(),
            deps.clock.clone(),
        ));
        let chores = Arc::new(ChoreService::new(
            deps.chores.clone(),
            deps.children.clone(),
            deps.clock.clone(),
        ));
        Self {
            auth: Arc::new(AuthService::new(
                deps.users.clone(),
                deps.refresh_tokens.clone(),
                deps.hasher.clone(),
                deps.tokens.clone(),
                deps.clock.clone(),
                deps.access_ttl_secs,
                deps.refresh_ttl_secs,
            )),
            children,
            allowances,
            payouts,
            chores,
            ledger: Arc::new(LedgerService::new(deps.ledger.clone())),
        }
    }
}
