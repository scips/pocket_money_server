//! Route modules. Each owns one resource and returns a `Router<AppState>`.

pub mod allowances;
pub mod auth;
pub mod children;
pub mod chores;
pub mod ledger;
pub mod payouts;
pub mod system;

use crate::application::ports::Principal;
use crate::domain::entities::Role;
use crate::interface::http::ApiError;

/// Reject a non-parent caller.
pub(crate) fn require_parent(principal: &Principal) -> Result<(), ApiError> {
    if principal.role == Role::Parent {
        Ok(())
    } else {
        Err(ApiError::new(
            axum::http::StatusCode::FORBIDDEN,
            "auth",
            "This action is not permitted",
        ))
    }
}
