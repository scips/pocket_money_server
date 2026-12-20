//! Authenticated family member.

use uuid::Uuid;

/// Permission scope carried in the access token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// May manage allowances, payouts, chores, and children.
    Parent,
    /// May view chores and claim them.
    Child,
}

impl Role {
    /// Stable token claim value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Parent => "parent",
            Self::Child => "child",
        }
    }

    /// Parse a claim value.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "parent" => Some(Self::Parent),
            "child" => Some(Self::Child),
            _ => None,
        }
    }
}

/// A login identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    /// Stable identifier (JWT `sub`).
    pub id: Uuid,
    /// Family this user belongs to.
    pub family_id: Uuid,
    /// Lowercase login email.
    pub email: String,
    /// Argon2id password hash (never serialized to clients).
    pub password_hash: String,
    /// Permission scope.
    pub role: Role,
    /// Human-readable name.
    pub display_name: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_round_trips() {
        assert_eq!(Role::parse(Role::Parent.as_str()), Some(Role::Parent));
        assert_eq!(Role::parse(Role::Child.as_str()), Some(Role::Child));
        assert_eq!(Role::parse("admin"), None);
    }
}
