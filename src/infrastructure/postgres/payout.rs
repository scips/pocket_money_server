use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::domain::entities::{LedgerEntry, Payout};
use crate::domain::repositories::PayoutRepository;
use crate::infrastructure::postgres::map_db;
use crate::shared::error::Result;
use crate::shared::money::Currency;

#[derive(FromRow)]
pub(crate) struct PayoutRow {
    pub id: Uuid,
    pub child_id: Uuid,
    pub amount_minor: i64,
    pub currency: String,
    pub paid_at: DateTime<Utc>,
    pub note: Option<String>,
}

impl TryFrom<PayoutRow> for Payout {
    type Error = crate::shared::error::AppError;

    fn try_from(row: PayoutRow) -> Result<Self> {
        Ok(Self {
            id: row.id,
            child_id: row.child_id,
            amount_minor: row.amount_minor,
            currency: Currency::parse(&row.currency)?,
            paid_at: row.paid_at,
            note: row.note,
        })
    }
}

/// PostgreSQL payout repository. Writes are append-only and transactional.
pub struct PgPayouts {
    pool: PgPool,
}

impl PgPayouts {
    /// Construct with a pool.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl PayoutRepository for PgPayouts {
    async fn list_by_child(&self, child_id: Uuid) -> Result<Vec<Payout>> {
        let rows: Vec<PayoutRow> = sqlx::query_as(
            "SELECT id, child_id, amount_minor, currency, paid_at, note FROM payouts WHERE child_id = $1 ORDER BY paid_at",
        )
        .bind(child_id)
        .fetch_all(&self.pool)
        .await
        .map_err(map_db)?;
        rows.into_iter().map(Payout::try_from).collect()
    }

    async fn sum_through(&self, child_id: Uuid, through: DateTime<Utc>) -> Result<i64> {
        sqlx::query_scalar::<_, i64>(
            "SELECT COALESCE(SUM(amount_minor), 0) FROM payouts WHERE child_id = $1 AND paid_at <= $2",
        )
        .bind(child_id)
        .bind(through)
        .fetch_one(&self.pool)
        .await
        .map_err(map_db)
    }

    async fn insert_with_ledger(&self, payout: &Payout, entry: &LedgerEntry) -> Result<Payout> {
        let mut tx = self.pool.begin().await.map_err(map_db)?;
        sqlx::query(
            "INSERT INTO payouts (id, child_id, amount_minor, currency, paid_at, note) VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(payout.id)
        .bind(payout.child_id)
        .bind(payout.amount_minor)
        .bind(payout.currency.as_str())
        .bind(payout.paid_at)
        .bind(payout.note.as_deref())
        .execute(&mut *tx)
        .await
        .map_err(map_db)?;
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
        tx.commit().await.map_err(map_db)?;
        Ok(payout.clone())
    }
}
