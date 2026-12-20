use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::domain::entities::Child;
use crate::domain::repositories::ChildRepository;
use crate::infrastructure::postgres::map_db;
use crate::shared::error::{AppError, Result};

#[derive(FromRow)]
pub(crate) struct ChildRow {
    pub id: Uuid,
    pub family_id: Uuid,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl From<ChildRow> for Child {
    fn from(row: ChildRow) -> Self {
        Self {
            id: row.id,
            family_id: row.family_id,
            display_name: row.display_name,
            avatar_url: row.avatar_url,
            created_at: row.created_at,
            updated_at: row.updated_at,
            version: u32::try_from(row.version).unwrap_or(u32::MAX),
        }
    }
}

pub(crate) const CHILD_COLUMNS: &str =
    "id, family_id, display_name, avatar_url, created_at, updated_at, version";

/// PostgreSQL child repository.
pub struct PgChildren {
    pool: PgPool,
}

impl PgChildren {
    /// Construct with a pool.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ChildRepository for PgChildren {
    async fn list_by_family(&self, family_id: Uuid) -> Result<Vec<Child>> {
        let query = format!(
            "SELECT {CHILD_COLUMNS} FROM children WHERE family_id = $1 ORDER BY display_name"
        );
        let rows: Vec<ChildRow> = sqlx::query_as(&query)
            .bind(family_id)
            .fetch_all(&self.pool)
            .await
            .map_err(map_db)?;
        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn get(&self, id: Uuid) -> Result<Child> {
        let query = format!("SELECT {CHILD_COLUMNS} FROM children WHERE id = $1");
        let row: ChildRow = sqlx::query_as(&query)
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .map_err(map_db)?;
        Ok(row.into())
    }

    async fn insert(&self, child: &Child) -> Result<Child> {
        sqlx::query(
            "INSERT INTO children (id, family_id, display_name, avatar_url) VALUES ($1, $2, $3, $4)",
        )
        .bind(child.id)
        .bind(child.family_id)
        .bind(&child.display_name)
        .bind(child.avatar_url.as_deref())
        .execute(&self.pool)
        .await
        .map_err(map_db)?;
        Ok(child.clone())
    }

    async fn update(&self, child: &Child, expected_version: u32) -> Result<Child> {
        let mut tx = self.pool.begin().await.map_err(map_db)?;
        let stored: i64 = sqlx::query_scalar("SELECT version FROM children WHERE id = $1")
            .bind(child.id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(map_db)?
            .ok_or_else(|| AppError::not_found("child not found"))?;
        let actual = u32::try_from(stored).unwrap_or(u32::MAX);
        if actual != expected_version {
            return Err(AppError::Conflict {
                expected: expected_version,
                actual,
            });
        }
        let result = sqlx::query(
            "UPDATE children SET display_name = $1, avatar_url = $2, updated_at = $3, version = version + 1 WHERE id = $4 AND version = $5",
        )
        .bind(&child.display_name)
        .bind(child.avatar_url.as_deref())
        .bind(child.updated_at)
        .bind(child.id)
        .bind(i64::from(expected_version))
        .execute(&mut *tx)
        .await
        .map_err(map_db)?;
        if result.rows_affected() != 1 {
            return Err(AppError::Conflict {
                expected: expected_version,
                actual,
            });
        }
        tx.commit().await.map_err(map_db)?;
        Ok(child.clone())
    }
}
