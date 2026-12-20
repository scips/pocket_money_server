use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::domain::entities::{LedgerEntry, LedgerType};
use crate::domain::repositories::LedgerRepository;
use crate::infrastructure::postgres::map_db;
use crate::shared::error::{AppError, Result};
use crate::shared::money::Currency;

#[derive(FromRow)]
pub(crate) struct LedgerRow {
    pub id: Uuid,
    pub child_id: Uuid,
    pub entry_type: String,
    pub amount_minor: i64,
    pub currency: String,
    pub reference_id: Uuid,
    pub created_at: DateTime<Utc>,
}

impl TryFrom<LedgerRow> for LedgerEntry {
    type Error = AppError;

    fn try_from(row: LedgerRow) -> Result<Self> {
        let entry_type = match row.entry_type.as_str() {
            "allowance" => LedgerType::Allowance,
            "chore" => LedgerType::Chore,
            "adjustment" => LedgerType::Adjustment,
            _ => {
                return Err(AppError::Internal(
                    "stored ledger type is invalid".to_owned(),
                ))
            }
        };
        Ok(Self {
            id: row.id,
            child_id: row.child_id,
            entry_type,
            amount_minor: row.amount_minor,
            currency: Currency::parse(&row.currency)?,
            reference_id: row.reference_id,
            created_at: row.created_at,
        })
    }
}

/// PostgreSQL ledger repository (append-only).
pub struct PgLedger {
    pool: PgPool,
}

impl PgLedger {
    /// Construct with a pool.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl LedgerRepository for PgLedger {
    async fn list_by_child(&self, child_id: Uuid) -> Result<Vec<LedgerEntry>> {
        let rows: Vec<LedgerRow> = sqlx::query_as(
            "SELECT id, child_id, type AS entry_type, amount_minor, currency, reference_id, created_at FROM ledger_entries WHERE child_id = $1 ORDER BY created_at",
        )
        .bind(child_id)
        .fetch_all(&self.pool)
        .await
        .map_err(map_db)?;
        rows.into_iter().map(LedgerEntry::try_from).collect()
    }

    async fn append(&self, entry: &LedgerEntry) -> Result<LedgerEntry> {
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
        .execute(&self.pool)
        .await
        .map_err(map_db)?;
        Ok(entry.clone())
    }
}
