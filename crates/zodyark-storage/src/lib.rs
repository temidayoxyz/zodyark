//! Typed `SQLite` services. React never receives database access.

use chrono::{DateTime, Duration, Utc};
use sqlx::{
    Row, SqlitePool,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
};
use std::{path::Path, str::FromStr};
use thiserror::Error;
use zodyark_ai::AiProfile;
use zodyark_core::{AppSettings, NetworkSnapshot, UsageSample, UsageSourceKind};
use zodyark_diagnostics::Diagnosis;
use zodyark_forecast::Forecast;
use zodyark_router::RouterProfile;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("database operation failed: {0}")]
    Sqlx(#[from] sqlx::Error),
    #[error("stored data could not be decoded: {0}")]
    Decode(#[from] serde_json::Error),
    #[error("stored timestamp could not be decoded: {0}")]
    Timestamp(String),
    #[error("database migration failed: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
    #[error("database path is not valid UTF-8")]
    InvalidPath,
}

fn parse_storage_time(value: &str) -> Result<DateTime<Utc>, StorageError> {
    DateTime::parse_from_rfc3339(value)
        .map(|time| time.with_timezone(&Utc))
        .map_err(|error| StorageError::Timestamp(error.to_string()))
}

#[derive(Clone)]
pub struct Storage {
    pool: SqlitePool,
}

impl Storage {
    pub async fn open(path: &Path) -> Result<Self, StorageError> {
        let path_text = path.to_str().ok_or(StorageError::InvalidPath)?;
        let options = SqliteConnectOptions::from_str(&format!("sqlite://{path_text}"))?
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .synchronous(SqliteSynchronous::Normal)
            .foreign_keys(true)
            .busy_timeout(std::time::Duration::from_secs(5));
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await?;
        sqlx::migrate!().run(&pool).await?;
        Ok(Self { pool })
    }

    pub async fn in_memory() -> Result<Self, StorageError> {
        let options = SqliteConnectOptions::from_str("sqlite::memory:")?
            .journal_mode(SqliteJournalMode::Memory)
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await?;
        sqlx::migrate!().run(&pool).await?;
        Ok(Self { pool })
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    pub async fn load_settings(&self) -> Result<AppSettings, StorageError> {
        let row = sqlx::query("SELECT value_json FROM app_settings WHERE id = 1")
            .fetch_optional(&self.pool)
            .await?;
        row.map_or(Ok(AppSettings::default()), |row| {
            let value: String = row.try_get("value_json")?;
            Ok(serde_json::from_str(&value)?)
        })
    }

    pub async fn save_settings(&self, settings: &AppSettings) -> Result<(), StorageError> {
        let value = serde_json::to_string(settings)?;
        sqlx::query(
            "INSERT INTO app_settings (id, value_json, updated_at) VALUES (1, ?, ?) \
             ON CONFLICT(id) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
        )
        .bind(value).bind(Utc::now().to_rfc3339()).execute(&self.pool).await?;
        Ok(())
    }

    pub async fn insert_snapshot(&self, snapshot: &NetworkSnapshot) -> Result<(), StorageError> {
        sqlx::query(
            "INSERT INTO snapshots (observed_at, network_profile_id, session_id, condition, health_score, payload_json) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(snapshot.observed_at.to_rfc3339())
        .bind(snapshot.network_profile_id.map(|id| id.to_string()))
        .bind(snapshot.session_id.map(|id| id.to_string()))
        .bind(serde_json::to_value(snapshot.condition)?.as_str().unwrap_or("unknown"))
        .bind(snapshot.health_score)
        .bind(serde_json::to_string(snapshot)?)
        .execute(&self.pool).await?;
        Ok(())
    }

    pub async fn query_history(
        &self,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
        limit: u32,
    ) -> Result<Vec<NetworkSnapshot>, StorageError> {
        // Rank only the covering index. Fetch JSON for selected rows only.
        let rows = sqlx::query(
            "WITH ranked AS (
                SELECT id, row_number() OVER (ORDER BY observed_at, id) AS n,
                       (SELECT count(*) FROM snapshots WHERE observed_at >= ?1 AND observed_at <= ?2) AS total
                FROM snapshots WHERE observed_at >= ?1 AND observed_at <= ?2
             )
             SELECT s.payload_json FROM ranked r JOIN snapshots s ON s.id = r.id
             WHERE ?3 > 0 AND (total <= ?3 OR n = total OR
                (?3 > 1 AND ((n-1)*(?3-1)) % (total-1) < ?3-1 AND n < total))
             ORDER BY n",
        )
        .bind(from.to_rfc3339())
        .bind(to.to_rfc3339())
        .bind(i64::from(limit.min(10_000)))
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|row| {
                let payload: String = row.try_get("payload_json")?;
                Ok(serde_json::from_str(&payload)?)
            })
            .collect()
    }

    pub async fn insert_diagnosis(&self, diagnosis: &Diagnosis) -> Result<(), StorageError> {
        let diagnosis_type = serde_json::to_value(diagnosis.diagnosis_type)?
            .as_str()
            .unwrap_or("insufficient_data")
            .to_string();
        sqlx::query(
            "INSERT OR REPLACE INTO diagnoses (id, created_at, diagnosis_type, is_active, payload_json) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(diagnosis.id.to_string()).bind(diagnosis.created_at.to_rfc3339())
        .bind(diagnosis_type).bind(diagnosis.is_active).bind(serde_json::to_string(diagnosis)?)
        .execute(&self.pool).await?;
        Ok(())
    }

    pub async fn query_diagnoses(
        &self,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
        limit: u32,
    ) -> Result<Vec<Diagnosis>, StorageError> {
        let rows = sqlx::query(
            "SELECT payload_json FROM diagnoses WHERE created_at >= ? AND created_at <= ? ORDER BY created_at DESC LIMIT ?",
        )
        .bind(from.to_rfc3339()).bind(to.to_rfc3339()).bind(i64::from(limit.min(10_000)))
        .fetch_all(&self.pool).await?;
        rows.into_iter()
            .map(|row| {
                let payload: String = row.try_get("payload_json")?;
                Ok(serde_json::from_str(&payload)?)
            })
            .collect()
    }

    pub async fn insert_forecast(&self, forecast: &Forecast) -> Result<(), StorageError> {
        sqlx::query(
            "INSERT OR REPLACE INTO forecasts (generated_at, network_profile_id, algorithm_version, payload_json) VALUES (?, NULL, ?, ?)",
        )
        .bind(forecast.generated_at.to_rfc3339()).bind("internet-weather-v1")
        .bind(serde_json::to_string(forecast)?).execute(&self.pool).await?;
        Ok(())
    }

    pub async fn list_ai_profiles(&self) -> Result<Vec<AiProfile>, StorageError> {
        let rows = sqlx::query("SELECT payload_json FROM ai_profiles ORDER BY display_name")
            .fetch_all(&self.pool)
            .await?;
        rows.into_iter()
            .map(|row| {
                let payload: String = row.try_get("payload_json")?;
                Ok(serde_json::from_str(&payload)?)
            })
            .collect()
    }

    pub async fn save_ai_profile(&self, profile: &AiProfile) -> Result<(), StorageError> {
        sqlx::query(
            "INSERT INTO ai_profiles (id, display_name, enabled, payload_json, updated_at) VALUES (?, ?, ?, ?, ?) \
             ON CONFLICT(id) DO UPDATE SET display_name=excluded.display_name, enabled=excluded.enabled, payload_json=excluded.payload_json, updated_at=excluded.updated_at",
        )
        .bind(profile.id.to_string()).bind(&profile.display_name).bind(profile.enabled)
        .bind(serde_json::to_string(profile)?).bind(Utc::now().to_rfc3339())
        .execute(&self.pool).await?;
        Ok(())
    }

    pub async fn delete_ai_profile(&self, id: uuid::Uuid) -> Result<(), StorageError> {
        sqlx::query("DELETE FROM ai_profiles WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn list_router_profiles(&self) -> Result<Vec<RouterProfile>, StorageError> {
        let rows = sqlx::query("SELECT payload_json FROM router_profiles ORDER BY display_name")
            .fetch_all(&self.pool)
            .await?;
        rows.into_iter()
            .map(|row| {
                let payload: String = row.try_get("payload_json")?;
                Ok(serde_json::from_str(&payload)?)
            })
            .collect()
    }

    fn usage_kind_label(kind: UsageSourceKind) -> String {
        serde_json::to_value(kind)
            .ok()
            .and_then(|value| value.as_str().map(str::to_string))
            .unwrap_or_else(|| "local_interface".into())
    }

    /// Adds hourly deltas into the stored hour buckets. Repeated flushes of
    /// the same hour accumulate rather than overwrite.
    pub async fn record_usage_samples(&self, samples: &[UsageSample]) -> Result<(), StorageError> {
        let mut transaction = self.pool.begin().await?;
        for sample in samples {
            sqlx::query(
                "INSERT INTO usage_samples (bucket_start, source_kind, source_id, rx_bytes, tx_bytes) \
                 VALUES (?, ?, ?, ?, ?) \
                 ON CONFLICT(bucket_start, source_kind, source_id) DO UPDATE SET \
                 rx_bytes = rx_bytes + excluded.rx_bytes, tx_bytes = tx_bytes + excluded.tx_bytes",
            )
            .bind(sample.bucket_start.to_rfc3339())
            .bind(Self::usage_kind_label(sample.kind))
            .bind(&sample.source_id)
            .bind(i64::try_from(sample.rx_bytes).unwrap_or(i64::MAX))
            .bind(i64::try_from(sample.tx_bytes).unwrap_or(i64::MAX))
            .execute(&mut *transaction)
            .await?;
        }
        transaction.commit().await?;
        Ok(())
    }

    pub async fn query_usage(
        &self,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> Result<Vec<UsageSample>, StorageError> {
        let rows = sqlx::query(
            "SELECT bucket_start, source_kind, source_id, rx_bytes, tx_bytes FROM usage_samples \
             WHERE bucket_start >= ? AND bucket_start <= ? ORDER BY bucket_start ASC LIMIT 200000",
        )
        .bind(from.to_rfc3339())
        .bind(to.to_rfc3339())
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|row| {
                let bucket_start: String = row.try_get("bucket_start")?;
                let kind: String = row.try_get("source_kind")?;
                Ok(UsageSample {
                    bucket_start: parse_storage_time(&bucket_start)?,
                    kind: serde_json::from_value::<UsageSourceKind>(serde_json::Value::String(
                        kind,
                    ))?,
                    source_id: row.try_get("source_id")?,
                    rx_bytes: u64::try_from(row.try_get::<i64, _>("rx_bytes")?).unwrap_or(0),
                    tx_bytes: u64::try_from(row.try_get::<i64, _>("tx_bytes")?).unwrap_or(0),
                })
            })
            .collect()
    }

    pub async fn enforce_retention(&self, retention_days: u16) -> Result<u64, StorageError> {
        let cutoff =
            (Utc::now() - Duration::days(i64::from(retention_days.clamp(1, 3650)))).to_rfc3339();
        let mut transaction = self.pool.begin().await?;
        let snapshots = sqlx::query("DELETE FROM snapshots WHERE observed_at < ?")
            .bind(&cutoff)
            .execute(&mut *transaction)
            .await?
            .rows_affected();
        let diagnoses = sqlx::query("DELETE FROM diagnoses WHERE created_at < ?")
            .bind(&cutoff)
            .execute(&mut *transaction)
            .await?
            .rows_affected();
        sqlx::query("DELETE FROM forecasts WHERE generated_at < ?")
            .bind(&cutoff)
            .execute(&mut *transaction)
            .await?;
        sqlx::query("DELETE FROM app_events WHERE occurred_at < ?")
            .bind(&cutoff)
            .execute(&mut *transaction)
            .await?;
        transaction.commit().await?;
        Ok(snapshots + diagnoses)
    }

    /// Prunes measured data-usage history on its own, longer retention window
    /// so yearly views keep a full year of hourly buckets.
    pub async fn enforce_usage_retention(&self, retention_days: u16) -> Result<u64, StorageError> {
        let cutoff =
            (Utc::now() - Duration::days(i64::from(retention_days.clamp(1, 3650)))).to_rfc3339();
        let deleted = sqlx::query("DELETE FROM usage_samples WHERE bucket_start < ?")
            .bind(&cutoff)
            .execute(&self.pool)
            .await?
            .rows_affected();
        Ok(deleted)
    }

    pub async fn clear_history(&self) -> Result<(), StorageError> {
        let mut transaction = self.pool.begin().await?;
        sqlx::query("DELETE FROM forecast_outcomes")
            .execute(&mut *transaction)
            .await?;
        sqlx::query("DELETE FROM forecasts")
            .execute(&mut *transaction)
            .await?;
        sqlx::query("DELETE FROM diagnoses")
            .execute(&mut *transaction)
            .await?;
        sqlx::query("DELETE FROM snapshots")
            .execute(&mut *transaction)
            .await?;
        sqlx::query("DELETE FROM network_sessions")
            .execute(&mut *transaction)
            .await?;
        sqlx::query("DELETE FROM app_events")
            .execute(&mut *transaction)
            .await?;
        sqlx::query("DELETE FROM usage_samples")
            .execute(&mut *transaction)
            .await?;
        transaction.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn fresh_database_has_wal_and_foreign_keys() -> Result<(), StorageError> {
        let directory = tempfile::tempdir().map_err(sqlx::Error::Io)?;
        let database = Storage::open(&directory.path().join("zodyark.db")).await?;
        let journal: String = sqlx::query_scalar("PRAGMA journal_mode")
            .fetch_one(database.pool())
            .await?;
        let foreign_keys: i64 = sqlx::query_scalar("PRAGMA foreign_keys")
            .fetch_one(database.pool())
            .await?;
        assert_eq!(journal.to_lowercase(), "wal");
        assert_eq!(foreign_keys, 1);
        Ok(())
    }

    #[tokio::test]
    async fn sustained_history_reopens_and_detects_corruption() -> Result<(), StorageError> {
        let directory = tempfile::tempdir().map_err(sqlx::Error::Io)?;
        let path = directory.path().join("history.db");
        let start = Utc::now() - Duration::days(4);
        for cycle in 0..4 {
            let db = Storage::open(&path).await?;
            for i in 0..3000 {
                db.insert_snapshot(&NetworkSnapshot::unknown(
                    start + Duration::seconds((cycle * 3000 + i) * 15),
                ))
                .await?;
            }
            let rows = db.query_history(start, Utc::now(), 1800).await?;
            assert_eq!(rows.len(), 1800);
            assert_eq!(rows[0].observed_at, start);
            assert_eq!(
                rows[1799].observed_at,
                start + Duration::seconds(((cycle + 1) * 3000 - 1) * 15)
            );
            db.pool().close().await;
        }
        let db = Storage::open(&path).await?;
        sqlx::query("UPDATE snapshots SET payload_json='broken' WHERE id=1")
            .execute(db.pool())
            .await?;
        assert!(matches!(
            db.query_history(start, Utc::now(), 2).await,
            Err(StorageError::Decode(_))
        ));
        db.clear_history().await?;
        assert_eq!(db.query_history(start, Utc::now(), 2).await?.len(), 0);
        Ok(())
    }

    #[tokio::test]
    async fn settings_round_trip() -> Result<(), StorageError> {
        let database = Storage::in_memory().await?;
        let settings = AppSettings {
            retention_days: 90,
            ..AppSettings::default()
        };
        database.save_settings(&settings).await?;
        assert_eq!(database.load_settings().await?, settings);
        Ok(())
    }

    #[tokio::test]
    async fn sampling_spans_requested_history() -> Result<(), StorageError> {
        let db = Storage::in_memory().await?;
        let start = Utc::now();
        for i in 0..101 {
            db.insert_snapshot(&NetworkSnapshot::unknown(start + Duration::seconds(i)))
                .await?;
        }
        for limit in [0, 1, 2, 7, 100, 101, 102] {
            let rows = db
                .query_history(start, start + Duration::seconds(100), limit)
                .await?;
            assert_eq!(rows.len(), limit.min(101) as usize);
            if limit > 1 {
                assert_eq!(rows[0].observed_at, start);
            }
            if limit > 0 {
                assert_eq!(
                    rows[rows.len() - 1].observed_at,
                    start + Duration::seconds(100)
                );
            }
        }
        Ok(())
    }

    fn usage_sample(
        bucket_start: DateTime<Utc>,
        kind: UsageSourceKind,
        source_id: &str,
        rx_bytes: u64,
    ) -> UsageSample {
        UsageSample {
            bucket_start,
            kind,
            source_id: source_id.into(),
            rx_bytes,
            tx_bytes: rx_bytes / 4,
        }
    }

    #[tokio::test]
    async fn usage_samples_accumulate_and_round_trip() -> Result<(), StorageError> {
        let database = Storage::in_memory().await?;
        let hour = Utc::now().to_rfc3339();
        let bucket = parse_storage_time(&hour)?;
        let first = usage_sample(bucket, UsageSourceKind::LocalInterface, "Wi-Fi", 1_000);
        database
            .record_usage_samples(std::slice::from_ref(&first))
            .await?;
        // A second flush within the same hour adds into the stored bucket.
        let second = usage_sample(bucket, UsageSourceKind::LocalInterface, "Wi-Fi", 500);
        database
            .record_usage_samples(std::slice::from_ref(&second))
            .await?;
        let router = usage_sample(bucket, UsageSourceKind::RouterWan, "wan", 9_000);
        database
            .record_usage_samples(std::slice::from_ref(&router))
            .await?;
        let samples = database
            .query_usage(bucket - Duration::hours(1), bucket + Duration::hours(1))
            .await?;
        assert_eq!(samples.len(), 2);
        let local = samples
            .iter()
            .find(|sample| sample.kind == UsageSourceKind::LocalInterface);
        assert_eq!(local.map(|sample| sample.rx_bytes), Some(1_500));
        let wan = samples
            .iter()
            .find(|sample| sample.kind == UsageSourceKind::RouterWan);
        assert_eq!(wan.map(|sample| sample.tx_bytes), Some(2_250));
        Ok(())
    }

    #[tokio::test]
    async fn usage_retention_prunes_only_old_buckets() -> Result<(), StorageError> {
        let database = Storage::in_memory().await?;
        let old = Utc::now() - Duration::days(400);
        let recent = Utc::now();
        database
            .record_usage_samples(&[
                usage_sample(old, UsageSourceKind::LocalInterface, "eth0", 10),
                usage_sample(recent, UsageSourceKind::LocalInterface, "eth0", 20),
            ])
            .await?;
        let deleted = database.enforce_usage_retention(365).await?;
        assert!(deleted >= 1);
        let remaining = database
            .query_usage(Utc::now() - Duration::days(500), Utc::now())
            .await?;
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].rx_bytes, 20);
        Ok(())
    }

    #[tokio::test]
    async fn clear_history_removes_usage_samples() -> Result<(), StorageError> {
        let database = Storage::in_memory().await?;
        let sample = usage_sample(Utc::now(), UsageSourceKind::RouterWan, "wan", 100);
        database
            .record_usage_samples(std::slice::from_ref(&sample))
            .await?;
        database.clear_history().await?;
        assert_eq!(
            database
                .query_usage(Utc::now() - Duration::days(1), Utc::now())
                .await?
                .len(),
            0
        );
        Ok(())
    }
}
