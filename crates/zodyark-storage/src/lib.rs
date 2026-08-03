//! Typed `SQLite` services. React never receives database access.

use chrono::{DateTime, Duration, Utc};
use sqlx::{
    Row, SqlitePool,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
};
use std::{path::Path, str::FromStr};
use thiserror::Error;
use zodyark_ai::AiProfile;
use zodyark_core::{AppSettings, NetworkSnapshot};
use zodyark_diagnostics::Diagnosis;
use zodyark_forecast::Forecast;
use zodyark_router::RouterProfile;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("database operation failed: {0}")]
    Sqlx(#[from] sqlx::Error),
    #[error("stored data could not be decoded: {0}")]
    Decode(#[from] serde_json::Error),
    #[error("database migration failed: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
    #[error("database path is not valid UTF-8")]
    InvalidPath,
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
        let rows = sqlx::query(
            "SELECT payload_json FROM snapshots WHERE observed_at >= ? AND observed_at <= ? \
             ORDER BY observed_at ASC LIMIT ?",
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
        sqlx::query("DELETE FROM app_events WHERE occurred_at < ?")
            .bind(&cutoff)
            .execute(&mut *transaction)
            .await?;
        transaction.commit().await?;
        Ok(snapshots + diagnoses)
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
}
