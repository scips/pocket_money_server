use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::domain::entities::{Allowance, Cadence};
use crate::domain::repositories::AllowanceRepository;
use crate::infrastructure::postgres::map_db;
use crate::shared::error::{AppError, Result};
use crate::shared::money::Currency;

#[derive(FromRow)]
pub(crate) struct AllowanceRow {
    pub id: Uuid,
    pub child_id: Uuid,
    pub amount_minor: i64,
    pub currency: String,
    pub cadence: String,
    pub start_date: NaiveDate,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl TryFrom<AllowanceRow> for Allowance {
    type Error = AppError;

    fn try_from(row: AllowanceRow) -> Result<Self> {
        let cadence = Cadence::parse(&row.cadence)
            .ok_or_else(|| AppError::Internal("stored cadence is invalid".to_owned()))?;
        Ok(Self {
            id: row.id,
            child_id: row.child_id,
            amount_minor: row.amount_minor,
            currency: Currency::parse(&row.currency)?,
            cadence,
            start_date: row.start_date,
            active: row.active,
            created_at: row.created_at,
            updated_at: row.updated_at,
            version: u32::try_from(row.version).unwrap_or(u32::MAX),
        })
    }
}

const COLUMNS: &str = "id, child_id, amount_minor, currency, cadence, start_date, active, created_at, updated_at, version";

/// PostgreSQL allowance repository.
pub struct PgAllowances {
    pool: PgPool,
}

impl PgAllowances {
    /// Construct with a pool.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AllowanceRepository for PgAllowances {
    async fn list_by_child(&self, child_id: Uuid) -> Result<Vec<Allowance>> {
        let query = format!(
            "SELECT {COLUMNS} FROM allowances WHERE child_id = $1 ORDER BY created_at DESC"
        );
        let rows: Vec<AllowanceRow> = sqlx::query_as(&query)
            .bind(child_id)
            .fetch_all(&self.pool)
            .await
            .map_err(map_db)?;
        rows.into_iter().map(Allowance::try_from).collect()
    }

    async fn get(&self, id: Uuid) -> Result<Allowance> {
        let query = format!("SELECT {COLUMNS} FROM allowances WHERE id = $1");
        let row: AllowanceRow = sqlx::query_as(&query)
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .map_err(map_db)?;
        Allowance::try_from(row)
    }

    async fn active_for_child(&self, child_id: Uuid) -> Result<Option<Allowance>> {
        let query =
            format!("SELECT {COLUMNS} FROM allowances WHERE child_id = $1 AND active = TRUE");
        let row: Option<AllowanceRow> = sqlx::query_as(&query)
            .bind(child_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(map_db)?;
        row.map(Allowance::try_from).transpose()
    }

    async fn insert(&self, allowance: &Allowance) -> Result<Allowance> {
        let mut tx = self.pool.begin().await.map_err(map_db)?;
        sqlx::query("UPDATE allowances SET active = FALSE, version = version + 1 WHERE child_id = $1 AND active = TRUE")
            .bind(allowance.child_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db)?;
        sqlx::query(
            "INSERT INTO allowances (id, child_id, amount_minor, currency, cadence, start_date, active) VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(allowance.id)
        .bind(allowance.child_id)
        .bind(allowance.amount_minor)
        .bind(allowance.currency.as_str())
        .bind(allowance.cadence.as_str())
        .bind(allowance.start_date)
        .bind(allowance.active)
        .execute(&mut *tx)
        .await
        .map_err(map_db)?;
        tx.commit().await.map_err(map_db)?;
        Ok(allowance.clone())
    }

    async fn update(&self, allowance: &Allowance, expected_version: u32) -> Result<Allowance> {
        let mut tx = self.pool.begin().await.map_err(map_db)?;
        let stored: i64 = sqlx::query_scalar("SELECT version FROM allowances WHERE id = $1")
            .bind(allowance.id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(map_db)?
            .ok_or_else(|| AppError::not_found("allowance not found"))?;
        let actual = u32::try_from(stored).unwrap_or(u32::MAX);
        if actual != expected_version {
            return Err(AppError::Conflict {
                expected: expected_version,
                actual,
            });
        }
        if allowance.active {
            sqlx::query("UPDATE allowances SET active = FALSE, version = version + 1 WHERE child_id = $1 AND active = TRUE AND id <> $2")
                .bind(allowance.child_id)
                .bind(allowance.id)
                .execute(&mut *tx)
                .await
                .map_err(map_db)?;
        }
        let result = sqlx::query(
            "UPDATE allowances SET amount_minor = $1, currency = $2, cadence = $3, start_date = $4, active = $5, updated_at = $6, version = version + 1 WHERE id = $7 AND version = $8",
        )
        .bind(allowance.amount_minor)
        .bind(allowance.currency.as_str())
        .bind(allowance.cadence.as_str())
        .bind(allowance.start_date)
        .bind(allowance.active)
        .bind(allowance.updated_at)
        .bind(allowance.id)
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
        Ok(allowance.clone())
    }
}
