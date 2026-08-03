PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS app_settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    value_json TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS network_profiles (
    id TEXT PRIMARY KEY,
    display_name TEXT NOT NULL,
    fingerprint TEXT NOT NULL UNIQUE,
    interface_kind TEXT NOT NULL,
    identity_confident INTEGER NOT NULL,
    first_seen_at TEXT NOT NULL,
    last_seen_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS network_sessions (
    id TEXT PRIMARY KEY,
    network_profile_id TEXT,
    started_at TEXT NOT NULL,
    ended_at TEXT,
    reason TEXT NOT NULL,
    FOREIGN KEY(network_profile_id) REFERENCES network_profiles(id) ON DELETE SET NULL
);

CREATE TABLE IF NOT EXISTS snapshots (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    observed_at TEXT NOT NULL,
    network_profile_id TEXT,
    session_id TEXT,
    condition TEXT NOT NULL,
    health_score REAL,
    payload_json TEXT NOT NULL,
    FOREIGN KEY(network_profile_id) REFERENCES network_profiles(id) ON DELETE SET NULL,
    FOREIGN KEY(session_id) REFERENCES network_sessions(id) ON DELETE SET NULL
);

CREATE INDEX IF NOT EXISTS idx_snapshots_observed_at ON snapshots(observed_at);
CREATE INDEX IF NOT EXISTS idx_snapshots_profile_time ON snapshots(network_profile_id, observed_at);

CREATE TABLE IF NOT EXISTS diagnoses (
    id TEXT PRIMARY KEY,
    created_at TEXT NOT NULL,
    diagnosis_type TEXT NOT NULL,
    is_active INTEGER NOT NULL,
    payload_json TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_diagnoses_created_at ON diagnoses(created_at);

CREATE TABLE IF NOT EXISTS forecasts (
    generated_at TEXT PRIMARY KEY,
    network_profile_id TEXT,
    algorithm_version TEXT NOT NULL,
    payload_json TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS forecast_outcomes (
    forecast_generated_at TEXT NOT NULL,
    window_start TEXT NOT NULL,
    predicted_probability REAL NOT NULL CHECK(predicted_probability BETWEEN 0 AND 1),
    actual_poor INTEGER,
    actual_score REAL,
    PRIMARY KEY(forecast_generated_at, window_start),
    FOREIGN KEY(forecast_generated_at) REFERENCES forecasts(generated_at) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS app_events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    occurred_at TEXT NOT NULL,
    event_type TEXT NOT NULL,
    severity TEXT NOT NULL,
    message TEXT NOT NULL,
    context_json TEXT NOT NULL DEFAULT '{}'
);

CREATE TABLE IF NOT EXISTS ai_profiles (
    id TEXT PRIMARY KEY,
    display_name TEXT NOT NULL,
    enabled INTEGER NOT NULL,
    payload_json TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS router_profiles (
    id TEXT PRIMARY KEY,
    display_name TEXT NOT NULL,
    adapter_id TEXT NOT NULL,
    payload_json TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

PRAGMA user_version = 1;
