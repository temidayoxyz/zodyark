PRAGMA foreign_keys = ON;

-- Hourly byte totals per measurement source. Deltas are added into the same
-- hour row by repeated flushes, so rows carry additive upserts.
CREATE TABLE IF NOT EXISTS usage_samples (
    bucket_start TEXT NOT NULL,
    source_kind TEXT NOT NULL,
    source_id TEXT NOT NULL,
    rx_bytes INTEGER NOT NULL,
    tx_bytes INTEGER NOT NULL,
    PRIMARY KEY (bucket_start, source_kind, source_id)
);

CREATE INDEX IF NOT EXISTS idx_usage_samples_bucket ON usage_samples(bucket_start);

PRAGMA user_version = 2;
