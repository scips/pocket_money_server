use async_trait::async_trait;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::domain::entities::{Role, User};
use crate::domain::repositories::UserRepository;
use crate::infrastructure::postgres::map_db;
use crate::shared::error::Result;

#[derive(FromRow)]
struct UserRow {
    id: Uuid,
    family_id: Uuid,
    email: String,
    password_hash: String,
    role: String,
    display_name: String,
}

impl From<UserRow> for User {
    fn from(row: UserRow) -> Self {
        Self {
            id: row.id,
            family_id: row.family_id,
            email: row.email,
            password_hash: row.password_hash,
            role: Role::parse(&row.role).unwrap_or(Role::Child),
            display_name: row.display_name,
        }
    }
}

/// PostgreSQL user repository.
pub struct PgUsers {
    pool: PgPool,
}

impl PgUsers {
    /// Construct with a pool.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserRepository for PgUsers {
    async fn find_by_email(&self, email: &str) -> Result<Option<User>> {
        let row: Option<UserRow> = sqlx::query_as(
            "SELECT id, family_id, email, password_hash, role, display_name FROM users WHERE email = $1",
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_db)?;
        Ok(row.map(Into::into))
    }

    async fn get(&self, id: Uuid) -> Result<User> {
        let row: UserRow = sqlx::query_as(
            "SELECT id, family_id, email, password_hash, role, display_name FROM users WHERE id = $1",
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(map_db)?;
        Ok(row.into())
    }

    async fn insert(&self, user: &User) -> Result<User> {
        sqlx::query(
            "INSERT INTO users (id, family_id, email, password_hash, role, display_name) VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(user.id)
        .bind(user.family_id)
        .bind(&user.email)
        .bind(&user.password_hash)
        .bind(user.role.as_str())
        .bind(&user.display_name)
        .execute(&self.pool)
        .await
        .map_err(map_db)?;
        Ok(user.clone())
    }
}
