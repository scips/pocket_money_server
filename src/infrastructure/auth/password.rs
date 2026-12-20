//! Argon2id password hashing (ADR-0003/§11).

use argon2::password_hash::{PasswordHash, SaltString};
use argon2::{Argon2, PasswordHasher as _, PasswordVerifier as _};
use async_trait::async_trait;
use rand::rngs::OsRng;

use crate::application::ports::PasswordHasher;
use crate::shared::error::{AppError, Result};

/// Argon2id hasher using a fresh random salt per password.
pub struct Argon2Hasher;

#[async_trait]
impl PasswordHasher for Argon2Hasher {
    async fn hash(&self, password: &str) -> Result<String> {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(|error| AppError::Internal(format!("password hashing failed: {error}")))
    }

    async fn verify(&self, password: &str, hash: &str) -> Result<bool> {
        let parsed = PasswordHash::new(hash)
            .map_err(|_| AppError::Internal("stored password hash is invalid".to_owned()))?;
        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn hashes_and_verifies() {
        let hasher = Argon2Hasher;
        let hash = hasher.hash("correct horse battery staple").await.unwrap();
        assert_ne!(hash, "correct horse battery staple");
        assert!(hasher
            .verify("correct horse battery staple", &hash)
            .await
            .unwrap());
        assert!(!hasher.verify("wrong password", &hash).await.unwrap());
    }

    #[tokio::test]
    async fn each_hash_uses_a_fresh_salt() {
        let hasher = Argon2Hasher;
        let first = hasher.hash("same-password").await.unwrap();
        let second = hasher.hash("same-password").await.unwrap();
        assert_ne!(first, second);
    }
}
