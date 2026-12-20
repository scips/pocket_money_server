use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

use crate::domain::entities::{Chore, ChoreStatus, LedgerEntry};
use crate::domain::repositories::{ChoreFilter, ChoreRepository};
use crate::infrastructure::postgres::map_db;
use crate::shared::error::{AppError, Result};
use crate::shared::money::Currency;

#[derive(FromRow)]
pub(crate) struct ChoreRow {
    pub id: Uuid,
    pub family_id: Uuid,
    pub assignee_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub reward_minor: i64,
    pub currency: String,
    pub status: String,
    pub due_date: Option<NaiveDate>,
    pub reviewer_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl TryFrom<ChoreRow> for Chore {
    type Error = AppError;

    fn try_from(row: ChoreRow) -> Result<Self> {
        let status = ChoreStatus::parse(&row.status)
            .ok_or_else(|| AppError::Internal("stored chore status is invalid".to_owned()))?;
        Ok(Self {
            id: row.id,
            family_id: row.family_id,
            assignee_id: row.assignee_id,
            title: row.title,
            description: row.description,
            reward_minor: row.reward_minor,
            currency: Currency::parse(&row.currency)?,
            status,
            due_date: row.due_date,
            reviewer_id: row.reviewer_id,
            created_at: row.created_at,
            updated_at: row.updated_at,
            version: u32::try_from(row.version).unwrap_or(u32::MAX),
        })
    }
}

const COLUMNS: &str = "id, family_id, assignee_id, title, description, reward_minor, currency, status, due_date, reviewer_id, created_at, updated_at, version";

/// PostgreSQL chore repository.
pub struct PgChores {
    pool: PgPool,
}

impl PgChores {
    /// Construct with a pool.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ChoreRepository for PgChores {
    async fn list(&self, filter: ChoreFilter) -> Result<Vec<Chore>> {
        let mut builder = QueryBuilder::<Postgres>::new(format!(
            "SELECT {COLUMNS} FROM chores WHERE family_id = "
        ));
        builder.push_bind(filter.family_id);
        if let Some(child_id) = filter.child_id {
            builder.push(" AND assignee_id = ");
            builder.push_bind(child_id);
        }
        if let Some(status) = filter.status {
            builder.push(" AND status = ");
            builder.push_bind(status.as_str());
        }
        builder.push(" ORDER BY created_at DESC");
        let rows: Vec<ChoreRow> = builder
            .build_query_as()
            .fetch_all(&self.pool)
            .await
            .map_err(map_db)?;
        rows.into_iter().map(Chore::try_from).collect()
    }

    async fn get(&self, id: Uuid) -> Result<Chore> {
        let query = format!("SELECT {COLUMNS} FROM chores WHERE id = $1");
        let row: ChoreRow = sqlx::query_as(&query)
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .map_err(map_db)?;
        Chore::try_from(row)
    }

    async fn insert(&self, chore: &Chore) -> Result<Chore> {
        sqlx::query(
            "INSERT INTO chores (id, family_id, assignee_id, title, description, reward_minor, currency, status, due_date) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(chore.id)
        .bind(chore.family_id)
        .bind(chore.assignee_id)
        .bind(&chore.title)
        .bind(chore.description.as_deref())
        .bind(chore.reward_minor)
        .bind(chore.currency.as_str())
        .bind(chore.status.as_str())
        .bind(chore.due_date)
        .execute(&self.pool)
        .await
        .map_err(map_db)?;
        Ok(chore.clone())
    }

    async fn update_with_ledger(
        &self,
        chore: &Chore,
        expected_version: u32,
        entry: Option<&LedgerEntry>,
    ) -> Result<Chore> {
        let mut tx = self.pool.begin().await.map_err(map_db)?;
        let stored: i64 = sqlx::query_scalar("SELECT version FROM chores WHERE id = $1")
            .bind(chore.id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(map_db)?
            .ok_or_else(|| AppError::not_found("chore not found"))?;
        let actual = u32::try_from(stored).unwrap_or(u32::MAX);
        if actual != expected_version {
            return Err(AppError::Conflict {
                expected: expected_version,
                actual,
            });
        }
        let result = sqlx::query(
            "UPDATE chores SET status = $1, reviewer_id = $2, updated_at = $3, version = version + 1 WHERE id = $4 AND version = $5",
        )
        .bind(chore.status.as_str())
        .bind(chore.reviewer_id)
        .bind(chore.updated_at)
        .bind(chore.id)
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
        if let Some(entry) = entry {
            sqlx::query(
                "INSERT INTO ledger_entries (id, child_id, type, amount_minor, currency, reference_id, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7)",
            )
            .bind(entry.id)
            .bind(entry.child_id)
            .bind(entry.entry_type.as_str())
            .bind(entry.amount_minor)
            .bind(entry.currency.as_str())
            .bind(entry.reference_id)
            .bind(entry.created_at)
            .execute(&mut *tx)
            .await
            .map_err(map_db)?;
        }
        tx.commit().await.map_err(map_db)?;
        Ok(chore.clone())
    }
}
