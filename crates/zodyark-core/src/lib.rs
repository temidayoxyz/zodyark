//! Pure domain types and deterministic scoring for Zodyark.

use chrono::{DateTime, Datelike, DurationRound, FixedOffset, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fmt::Write as _};
use thiserror::Error;
use ts_rs::TS;
use uuid::Uuid;

/// Stable application error categories suitable for UI and diagnostics.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub enum ErrorCategory {
    NetworkUnavailable,
    Timeout,
    Dns,
    Tls,
    Http,
    ProbeTarget,
    Database,
    Migration,
    RouterAuthentication,
    RouterUnsupported,
    RouterProtocol,
    AiAuthentication,
    AiRateLimit,
    AiMalformedResponse,
    SecretStore,
    Permission,
    Filesystem,
    Export,
    PlatformUnsupported,
    InternalInvariant,
}

/// Redaction-safe error returned across the desktop command boundary.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Eq, Error)]
#[error("{technical_message}")]
pub struct AppError {
    /// Stable machine-readable code.
    pub code: String,
    /// Broad category used for UI recovery actions.
    pub category: ErrorCategory,
    /// Technical message that is safe to display in advanced details.
    pub technical_message: String,
    /// Plain-language message suitable for ordinary users.
    pub user_message: String,
    /// Whether repeating the same action may succeed.
    pub retryable: bool,
    /// Redaction-safe structured context.
    pub context: BTreeMap<String, String>,
}

impl AppError {
    #[must_use]
    pub fn new(
        code: impl Into<String>,
        category: ErrorCategory,
        technical_message: impl Into<String>,
        user_message: impl Into<String>,
        retryable: bool,
    ) -> Self {
        Self {
            code: code.into(),
            category,
            technical_message: technical_message.into(),
            user_message: user_message.into(),
            retryable,
            context: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn with_context(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.context.insert(key.into(), value.into());
        self
    }
}

/// Human-facing connection state.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub enum ConnectionCondition {
    Excellent,
    Good,
    Fair,
    Poor,
    Critical,
    Offline,
    #[default]
    Unknown,
}

/// Kind of active network interface, when the platform can identify it.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub enum InterfaceKind {
    Ethernet,
    Wifi,
    Cellular,
    Satellite,
    Vpn,
    Loopback,
    Other,
    #[default]
    Unknown,
}

/// Coarse confidence label shared by scores and suitability results.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub enum ConfidenceLevel {
    #[default]
    VeryLow,
    Low,
    Medium,
    High,
    VeryHigh,
}

impl ConfidenceLevel {
    #[must_use]
    pub fn from_ratio(value: f64) -> Self {
        match value.clamp(0.0, 1.0) {
            value if value >= 0.9 => Self::VeryHigh,
            value if value >= 0.7 => Self::High,
            value if value >= 0.45 => Self::Medium,
            value if value >= 0.2 => Self::Low,
            _ => Self::VeryLow,
        }
    }
}

/// Intended use whose practical quality is assessed.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub enum ActivityKind {
    WebBrowsing,
    VoiceCall,
    VideoMeeting,
    Gaming,
    HdStreaming,
    UhdStreaming,
    LargeDownload,
    CloudBackup,
}

/// Suitability label for an activity.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub enum SuitabilityCondition {
    Good,
    Limited,
    Poor,
    Unknown,
}

/// Quality of the samples supporting a measurement.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS, PartialEq)]
pub struct SampleQuality {
    /// Successful samples in the rolling window.
    pub successful_samples: u32,
    /// Attempted samples in the rolling window.
    pub attempted_samples: u32,
    /// Number of independent target organizations represented.
    pub independent_targets: u8,
    /// Measurement methods used, such as `tcp` or `https`.
    pub methods: Vec<String>,
}

impl SampleQuality {
    #[must_use]
    pub fn confidence_ratio(&self) -> f64 {
        if self.attempted_samples == 0 {
            return 0.0;
        }
        let success = f64::from(self.successful_samples) / f64::from(self.attempted_samples);
        let diversity = (f64::from(self.independent_targets) / 3.0).clamp(0.0, 1.0);
        (success * 0.7 + diversity * 0.3).clamp(0.0, 1.0)
    }
}

/// One normalized point in the local measurement history.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct NetworkSnapshot {
    pub observed_at: DateTime<Utc>,
    pub network_profile_id: Option<Uuid>,
    pub session_id: Option<Uuid>,
    pub online: bool,
    pub interface_kind: InterfaceKind,
    pub interface_label: Option<String>,
    pub ipv4_available: bool,
    pub ipv6_available: bool,
    pub latency_ms: Option<f64>,
    pub latency_p95_ms: Option<f64>,
    pub jitter_ms: Option<f64>,
    pub packet_loss_percent: Option<f64>,
    pub dns_latency_ms: Option<f64>,
    pub http_latency_ms: Option<f64>,
    pub download_mbps: Option<f64>,
    pub upload_mbps: Option<f64>,
    pub loaded_latency_ms: Option<f64>,
    pub raw_health_score: Option<f64>,
    pub health_score: Option<f64>,
    pub condition: ConnectionCondition,
    pub confidence: ConfidenceLevel,
    pub sample_quality: SampleQuality,
}

impl NetworkSnapshot {
    #[must_use]
    pub fn unknown(now: DateTime<Utc>) -> Self {
        Self {
            observed_at: now,
            network_profile_id: None,
            session_id: None,
            online: false,
            interface_kind: InterfaceKind::Unknown,
            interface_label: None,
            ipv4_available: false,
            ipv6_available: false,
            latency_ms: None,
            latency_p95_ms: None,
            jitter_ms: None,
            packet_loss_percent: None,
            dns_latency_ms: None,
            http_latency_ms: None,
            download_mbps: None,
            upload_mbps: None,
            loaded_latency_ms: None,
            raw_health_score: None,
            health_score: None,
            condition: ConnectionCondition::Unknown,
            confidence: ConfidenceLevel::VeryLow,
            sample_quality: SampleQuality::default(),
        }
    }
}

/// Inputs consumed by the health score.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, TS, PartialEq)]
pub struct ScoreInput {
    pub has_active_interface: bool,
    pub confirmed_offline: bool,
    pub availability_ratio: Option<f64>,
    pub packet_loss_percent: Option<f64>,
    pub latency_ms: Option<f64>,
    pub jitter_ms: Option<f64>,
    pub dns_latency_ms: Option<f64>,
    pub http_latency_ms: Option<f64>,
}

/// Explainable output from the deterministic score.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct ScoreBreakdown {
    pub raw_score: Option<f64>,
    pub condition: ConnectionCondition,
    pub availability_score: Option<f64>,
    pub packet_loss_score: Option<f64>,
    pub latency_score: Option<f64>,
    pub jitter_score: Option<f64>,
    pub responsiveness_score: Option<f64>,
    pub limiting_component: Option<String>,
    pub available_weight: f64,
}

/// Central, versioned score thresholds.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq)]
pub struct ScoreConfig {
    pub excellent_min: f64,
    pub good_min: f64,
    pub fair_min: f64,
    pub poor_min: f64,
}

impl Default for ScoreConfig {
    fn default() -> Self {
        Self {
            excellent_min: 85.0,
            good_min: 70.0,
            fair_min: 50.0,
            poor_min: 25.0,
        }
    }
}

fn descending_score(value: f64, ideal: f64, unusable: f64) -> f64 {
    if value <= ideal {
        100.0
    } else if value >= unusable {
        0.0
    } else {
        100.0 * (unusable - value) / (unusable - ideal)
    }
}

#[must_use]
pub fn condition_for_score(score: f64, config: ScoreConfig) -> ConnectionCondition {
    if score >= config.excellent_min {
        ConnectionCondition::Excellent
    } else if score >= config.good_min {
        ConnectionCondition::Good
    } else if score >= config.fair_min {
        ConnectionCondition::Fair
    } else if score >= config.poor_min {
        ConnectionCondition::Poor
    } else if score > 0.0 {
        ConnectionCondition::Critical
    } else {
        ConnectionCondition::Offline
    }
}

#[must_use]
pub fn score_health(input: ScoreInput, config: ScoreConfig) -> ScoreBreakdown {
    if !input.has_active_interface || input.confirmed_offline {
        return ScoreBreakdown {
            raw_score: Some(0.0),
            condition: ConnectionCondition::Offline,
            availability_score: Some(0.0),
            packet_loss_score: None,
            latency_score: None,
            jitter_score: None,
            responsiveness_score: None,
            limiting_component: Some("availability".into()),
            available_weight: 0.3,
        };
    }

    let availability = input.availability_ratio.map(|v| v.clamp(0.0, 1.0) * 100.0);
    let loss = input
        .packet_loss_percent
        .map(|v| descending_score(v, 0.5, 20.0));
    let latency = input.latency_ms.map(|v| descending_score(v, 35.0, 450.0));
    let jitter = input.jitter_ms.map(|v| descending_score(v, 5.0, 120.0));
    let responsiveness = match (input.dns_latency_ms, input.http_latency_ms) {
        (Some(dns), Some(http)) => Some(
            descending_score(dns, 45.0, 800.0) * 0.45
                + descending_score(http, 180.0, 2_500.0) * 0.55,
        ),
        (Some(dns), None) => Some(descending_score(dns, 45.0, 800.0)),
        (None, Some(http)) => Some(descending_score(http, 180.0, 2_500.0)),
        (None, None) => None,
    };

    let components = [
        ("availability", availability, 0.30),
        ("packet_loss", loss, 0.25),
        ("latency", latency, 0.20),
        ("jitter", jitter, 0.15),
        ("responsiveness", responsiveness, 0.10),
    ];
    let available_weight: f64 = components
        .iter()
        .filter_map(|(_, value, weight)| value.map(|_| weight))
        .sum();
    let score = (available_weight >= 0.45).then(|| {
        components
            .iter()
            .filter_map(|(_, value, weight)| value.map(|score| score * weight))
            .sum::<f64>()
            / available_weight
    });
    let limiting_component = components
        .iter()
        .filter_map(|(name, value, _)| value.map(|value| (*name, value)))
        .min_by(|left, right| left.1.total_cmp(&right.1))
        .map(|(name, _)| name.to_string());
    ScoreBreakdown {
        raw_score: score,
        condition: score.map_or(ConnectionCondition::Unknown, |value| {
            condition_for_score(value, config)
        }),
        availability_score: availability,
        packet_loss_score: loss,
        latency_score: latency,
        jitter_score: jitter,
        responsiveness_score: responsiveness,
        limiting_component,
        available_weight,
    }
}

/// Applies an exponential moving average without hiding real outages.
#[must_use]
pub fn smooth_score(previous: Option<f64>, current: f64, alpha: f64, offline: bool) -> f64 {
    if offline {
        return 0.0;
    }
    previous.map_or(current, |old| {
        alpha.clamp(0.0, 1.0) * current + (1.0 - alpha.clamp(0.0, 1.0)) * old
    })
}

/// One concrete constraint on an activity.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct LimitingFactor {
    pub metric: String,
    pub explanation: String,
    pub observed_value: Option<f64>,
}

/// Practical assessment of a connection for one activity.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct ActivitySuitability {
    pub activity: ActivityKind,
    pub score: Option<f64>,
    pub condition: SuitabilityCondition,
    pub confidence: ConfidenceLevel,
    pub limiting_factors: Vec<LimitingFactor>,
    pub observed_at: DateTime<Utc>,
    pub throughput_measured: bool,
}

fn suitability_condition(score: Option<f64>) -> SuitabilityCondition {
    match score {
        Some(value) if value >= 70.0 => SuitabilityCondition::Good,
        Some(value) if value >= 45.0 => SuitabilityCondition::Limited,
        Some(_) => SuitabilityCondition::Poor,
        None => SuitabilityCondition::Unknown,
    }
}

#[must_use]
pub fn assess_activities(snapshot: &NetworkSnapshot) -> Vec<ActivitySuitability> {
    const ACTIVITIES: [ActivityKind; 8] = [
        ActivityKind::WebBrowsing,
        ActivityKind::VoiceCall,
        ActivityKind::VideoMeeting,
        ActivityKind::Gaming,
        ActivityKind::HdStreaming,
        ActivityKind::UhdStreaming,
        ActivityKind::LargeDownload,
        ActivityKind::CloudBackup,
    ];
    ACTIVITIES
        .into_iter()
        .map(|activity| assess_activity(activity, snapshot))
        .collect()
}

#[must_use]
pub fn assess_activity(activity: ActivityKind, snapshot: &NetworkSnapshot) -> ActivitySuitability {
    let latency = snapshot
        .latency_ms
        .map(|value| descending_score(value, 35.0, 450.0));
    let jitter = snapshot
        .jitter_ms
        .map(|value| descending_score(value, 5.0, 120.0));
    let loss = snapshot
        .packet_loss_percent
        .map(|value| descending_score(value, 0.5, 20.0));
    let dns = snapshot
        .dns_latency_ms
        .map(|value| descending_score(value, 45.0, 800.0));
    let download = snapshot.download_mbps;
    let upload = snapshot.upload_mbps;
    let (parts, needs_throughput): (Vec<(Option<f64>, f64)>, bool) = match activity {
        ActivityKind::WebBrowsing => (vec![(dns, 0.35), (latency, 0.30), (loss, 0.35)], false),
        ActivityKind::VoiceCall => (vec![(latency, 0.30), (jitter, 0.35), (loss, 0.35)], false),
        ActivityKind::VideoMeeting => (
            vec![
                (latency, 0.20),
                (jitter, 0.25),
                (loss, 0.30),
                (upload.map(|v| (v / 3.0 * 100.0).min(100.0)), 0.25),
            ],
            true,
        ),
        ActivityKind::Gaming => (vec![(latency, 0.45), (jitter, 0.30), (loss, 0.25)], false),
        ActivityKind::HdStreaming => (
            vec![
                (download.map(|v| (v / 8.0 * 100.0).min(100.0)), 0.55),
                (loss, 0.20),
                (jitter, 0.25),
            ],
            true,
        ),
        ActivityKind::UhdStreaming => (
            vec![
                (download.map(|v| (v / 25.0 * 100.0).min(100.0)), 0.65),
                (loss, 0.20),
                (jitter, 0.15),
            ],
            true,
        ),
        ActivityKind::LargeDownload => (
            vec![
                (download.map(|v| (v / 50.0 * 100.0).min(100.0)), 0.75),
                (loss, 0.25),
            ],
            true,
        ),
        ActivityKind::CloudBackup => (
            vec![
                (upload.map(|v| (v / 15.0 * 100.0).min(100.0)), 0.70),
                (loss, 0.30),
            ],
            true,
        ),
    };
    let available_weight: f64 = parts
        .iter()
        .filter_map(|(value, weight)| value.map(|_| weight))
        .sum();
    let score = (available_weight >= 0.5).then(|| {
        parts
            .iter()
            .filter_map(|(value, weight)| value.map(|value| value * weight))
            .sum::<f64>()
            / available_weight
    });
    let mut limiting_factors = Vec::new();
    if snapshot
        .packet_loss_percent
        .is_some_and(|value| value > 2.0)
    {
        limiting_factors.push(LimitingFactor {
            metric: "packet_loss".into(),
            explanation: "Failed requests can interrupt real-time traffic.".into(),
            observed_value: snapshot.packet_loss_percent,
        });
    }
    if snapshot.jitter_ms.is_some_and(|value| value > 30.0) {
        limiting_factors.push(LimitingFactor {
            metric: "jitter".into(),
            explanation: "Uneven response times can make calls and games unstable.".into(),
            observed_value: snapshot.jitter_ms,
        });
    }
    if needs_throughput && download.is_none() && upload.is_none() {
        limiting_factors.push(LimitingFactor {
            metric: "throughput".into(),
            explanation: "Limited estimate. Run a connection test for a more complete result."
                .into(),
            observed_value: None,
        });
    }
    ActivitySuitability {
        activity,
        score,
        condition: suitability_condition(score),
        confidence: ConfidenceLevel::from_ratio(
            snapshot.sample_quality.confidence_ratio()
                * if needs_throughput && download.is_none() && upload.is_none() {
                    0.65
                } else {
                    1.0
                },
        ),
        limiting_factors,
        observed_at: snapshot.observed_at,
        throughput_measured: download.is_some() || upload.is_some(),
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, TS, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub enum MonitoringProfile {
    DataSaver,
    #[default]
    Balanced,
    Detailed,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, TS, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub enum ThemePreference {
    #[default]
    System,
    Light,
    Dark,
}

fn default_usage_tracking_enabled() -> bool {
    true
}

fn default_usage_retention_days() -> u16 {
    400
}

/// User-controlled, privacy-preserving settings. Secrets are intentionally absent.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct AppSettings {
    pub onboarding_complete: bool,
    pub monitoring_profile: MonitoringProfile,
    pub start_at_login: bool,
    pub outage_notifications: bool,
    pub forecast_warnings: bool,
    pub keep_running_on_close: bool,
    pub retention_days: u16,
    pub theme: ThemePreference,
    pub debug_logging: bool,
    /// Count bytes transferred by this computer. Purely local.
    #[serde(default = "default_usage_tracking_enabled")]
    pub usage_tracking_enabled: bool,
    /// Poll the router's WAN byte counters over `UPnP` for whole-network usage.
    #[serde(default)]
    pub router_usage_polling_enabled: bool,
    /// Retention for hourly usage history, kept independently of probe history
    /// so yearly views remain possible (default keeps a year plus cushion).
    #[serde(default = "default_usage_retention_days")]
    pub usage_retention_days: u16,
    /// Optional monthly data cap for the quota indicator, in gibibytes.
    #[serde(default)]
    pub monthly_data_cap_gib: Option<u32>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            onboarding_complete: false,
            monitoring_profile: MonitoringProfile::Balanced,
            start_at_login: false,
            outage_notifications: true,
            forecast_warnings: true,
            keep_running_on_close: true,
            retention_days: 30,
            theme: ThemePreference::System,
            debug_logging: false,
            usage_tracking_enabled: default_usage_tracking_enabled(),
            router_usage_polling_enabled: false,
            usage_retention_days: default_usage_retention_days(),
            monthly_data_cap_gib: None,
        }
    }
}

/// Stable local network identity; source material never leaves the device.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Eq)]
pub struct NetworkProfile {
    pub id: Uuid,
    pub display_name: String,
    pub fingerprint: String,
    pub interface_kind: InterfaceKind,
    pub identity_confident: bool,
    pub first_seen_at: DateTime<Utc>,
    pub last_seen_at: DateTime<Utc>,
}

#[must_use]
pub fn hash_network_fingerprint(salt: &[u8], parts: &[&str]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(salt);
    for part in parts {
        hasher.update([0]);
        hasher.update(part.trim().as_bytes());
    }
    let digest = hasher.finalize();
    let mut output = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(&mut output, "{byte:02x}");
    }
    output
}

// ---------------------------------------------------------------------------
// Data usage accounting
//
// Usage is measured from monotonic byte counters (per network interface on
// this computer, or per uplink on a router). Counters are sampled on the
// monitoring tick, deltas accumulate into hour-aligned buckets, and buckets
// aggregate into local-calendar daily, weekly, monthly, and yearly periods.
// Intervals without samples stay absent; absence is never zero-filled.
// ---------------------------------------------------------------------------

/// Where a usage measurement originates.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq, Hash, Ord, PartialOrd)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub enum UsageSourceKind {
    /// One network adapter on the local computer.
    LocalInterface,
    /// The router's wide-area uplink: every device on the network combined.
    RouterWan,
    /// One specific device behind a router, when an adapter provides it.
    RouterDevice,
}

/// Bytes transferred during one hour, attributed to one source.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Eq)]
pub struct UsageSample {
    /// Hour-aligned UTC timestamp.
    pub bucket_start: DateTime<Utc>,
    pub kind: UsageSourceKind,
    /// Stable source identifier: interface name, `wan`, or a device address.
    pub source_id: String,
    #[ts(type = "number")]
    pub rx_bytes: u64,
    #[ts(type = "number")]
    pub tx_bytes: u64,
}

/// Aggregation period for usage reporting.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub enum UsagePeriod {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

/// Byte totals for a set of samples.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, TS, PartialEq, Eq)]
pub struct UsageTotals {
    #[ts(type = "number")]
    pub rx_bytes: u64,
    #[ts(type = "number")]
    pub tx_bytes: u64,
}

impl UsageTotals {
    #[must_use]
    pub fn total_bytes(&self) -> u64 {
        self.rx_bytes.saturating_add(self.tx_bytes)
    }

    fn add_sample(&mut self, sample: &UsageSample) {
        self.rx_bytes = self.rx_bytes.saturating_add(sample.rx_bytes);
        self.tx_bytes = self.tx_bytes.saturating_add(sample.tx_bytes);
    }
}

/// Totals for one measured source over a reporting range.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Eq)]
pub struct UsageSourceSummary {
    pub kind: UsageSourceKind,
    pub source_id: String,
    #[ts(type = "number")]
    pub rx_bytes: u64,
    #[ts(type = "number")]
    pub tx_bytes: u64,
    pub last_seen_at: Option<DateTime<Utc>>,
}

/// Usage aggregated over one daily, weekly, monthly, or yearly period.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Eq)]
pub struct UsageBucket {
    /// UTC start of the local-calendar period.
    pub start: DateTime<Utc>,
    #[ts(type = "number")]
    pub rx_bytes: u64,
    #[ts(type = "number")]
    pub tx_bytes: u64,
    /// Distinct hours with any recorded sample.
    pub covered_hours: u32,
    /// Hours of this bucket that intersect the reporting range.
    pub expected_hours: u32,
}

impl UsageBucket {
    /// Fraction of the bucket's expected span that has recorded samples.
    #[must_use]
    pub fn coverage(&self) -> Option<f64> {
        (self.expected_hours > 0).then(|| {
            f64::from(self.covered_hours.min(self.expected_hours)) / f64::from(self.expected_hours)
        })
    }
}

/// Which measurements a quota progress estimate is based on.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub enum UsageQuotaBasis {
    RouterWan,
    LocalOnly,
}

/// Progress against an optional monthly data cap.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Eq)]
pub struct UsageQuotaProgress {
    #[ts(type = "number")]
    pub cap_bytes: u64,
    #[ts(type = "number")]
    pub used_bytes: u64,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    pub basis: UsageQuotaBasis,
}

/// Complete usage report for a queried range.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct UsageReport {
    pub period: UsagePeriod,
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
    pub buckets: Vec<UsageBucket>,
    pub totals: UsageTotals,
    pub sources: Vec<UsageSourceSummary>,
    pub quota: Option<UsageQuotaProgress>,
}

/// Hour-aligned timestamp for a usage sample.
#[must_use]
pub fn usage_hour_start(time: DateTime<Utc>) -> DateTime<Utc> {
    time.duration_trunc(chrono::Duration::hours(1))
        .unwrap_or(time)
}

fn local_day_start(time: chrono::DateTime<FixedOffset>) -> chrono::DateTime<FixedOffset> {
    time.date_naive()
        .and_hms_opt(0, 0, 0)
        .and_then(|midnight| midnight.and_local_timezone(*time.offset()).earliest())
        .unwrap_or(time)
}

/// Returns the local-calendar period start and the following period's start.
fn local_period_bounds(
    time: chrono::DateTime<FixedOffset>,
    period: UsagePeriod,
) -> Option<(chrono::DateTime<FixedOffset>, chrono::DateTime<FixedOffset>)> {
    let day_start = local_day_start(time);
    match period {
        UsagePeriod::Daily => Some((day_start, day_start + chrono::Duration::days(1))),
        UsagePeriod::Weekly => {
            let monday = day_start
                - chrono::Duration::days(i64::from(
                    time.date_naive().weekday().num_days_from_monday(),
                ));
            Some((monday, monday + chrono::Duration::days(7)))
        }
        UsagePeriod::Monthly => {
            let (year, month) = (time.year(), time.month());
            let start = chrono::NaiveDate::from_ymd_opt(year, month, 1)?;
            let (next_year, next_month) = if month == 12 {
                (year + 1, 1)
            } else {
                (year, month + 1)
            };
            let next = chrono::NaiveDate::from_ymd_opt(next_year, next_month, 1)?;
            Some((
                start
                    .and_hms_opt(0, 0, 0)?
                    .and_local_timezone(*time.offset())
                    .single()?,
                next.and_hms_opt(0, 0, 0)?
                    .and_local_timezone(*time.offset())
                    .single()?,
            ))
        }
        UsagePeriod::Yearly => {
            let start = chrono::NaiveDate::from_ymd_opt(time.year(), 1, 1)?;
            let next = chrono::NaiveDate::from_ymd_opt(time.year() + 1, 1, 1)?;
            Some((
                start
                    .and_hms_opt(0, 0, 0)?
                    .and_local_timezone(*time.offset())
                    .single()?,
                next.and_hms_opt(0, 0, 0)?
                    .and_local_timezone(*time.offset())
                    .single()?,
            ))
        }
    }
}

/// Aggregates hourly samples into local-calendar period buckets. All samples
/// passed in are aggregated; filter by source beforehand when a narrower view
/// is needed. Labels are not stored, so summaries carry raw source ids.
#[must_use]
pub fn aggregate_usage(
    samples: &[UsageSample],
    period: UsagePeriod,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    offset: FixedOffset,
) -> UsageReport {
    #[derive(Default)]
    struct BucketAccumulator {
        rx_bytes: u64,
        tx_bytes: u64,
        hours: std::collections::BTreeSet<DateTime<Utc>>,
        next_start: Option<DateTime<Utc>>,
    }

    let mut buckets: BTreeMap<DateTime<Utc>, BucketAccumulator> = BTreeMap::new();
    let mut sources: BTreeMap<(UsageSourceKind, String), UsageSourceSummary> = BTreeMap::new();
    for sample in samples {
        let Some((start, next_start)) =
            local_period_bounds(sample.bucket_start.with_timezone(&offset), period)
        else {
            continue;
        };
        let start_utc = start.with_timezone(&Utc);
        let entry = buckets.entry(start_utc).or_default();
        entry.rx_bytes = entry.rx_bytes.saturating_add(sample.rx_bytes);
        entry.tx_bytes = entry.tx_bytes.saturating_add(sample.tx_bytes);
        entry.hours.insert(sample.bucket_start);
        entry.next_start = Some(next_start.with_timezone(&Utc));
        let summary = sources
            .entry((sample.kind, sample.source_id.clone()))
            .or_insert_with(|| UsageSourceSummary {
                kind: sample.kind,
                source_id: sample.source_id.clone(),
                rx_bytes: 0,
                tx_bytes: 0,
                last_seen_at: None,
            });
        summary.rx_bytes = summary.rx_bytes.saturating_add(sample.rx_bytes);
        summary.tx_bytes = summary.tx_bytes.saturating_add(sample.tx_bytes);
        summary.last_seen_at = Some(
            summary
                .last_seen_at
                .map_or(sample.bucket_start, |previous| {
                    previous.max(sample.bucket_start)
                }),
        );
    }
    let mut totals = UsageTotals::default();
    for sample in samples {
        totals.add_sample(sample);
    }
    UsageReport {
        period,
        from,
        to,
        buckets: buckets
            .into_iter()
            .map(|(start, entry)| {
                let next_start = entry
                    .next_start
                    .unwrap_or(start + chrono::Duration::days(1));
                let begin = start.max(from);
                let end = next_start.min(to);
                let expected_hours = if end > begin {
                    u32::try_from(((end - begin).num_minutes() + 59) / 60).unwrap_or(u32::MAX)
                } else {
                    0
                };
                UsageBucket {
                    start,
                    rx_bytes: entry.rx_bytes,
                    tx_bytes: entry.tx_bytes,
                    covered_hours: u32::try_from(entry.hours.len()).unwrap_or(u32::MAX),
                    expected_hours,
                }
            })
            .collect(),
        totals,
        sources: sources.into_values().collect(),
        quota: None,
    }
}

/// Builds month-to-date quota progress. `samples` must already be limited to
/// the current calendar month. Router uplink samples are preferred so the
/// estimate reflects the whole household when that source is available.
#[must_use]
pub fn monthly_quota_progress(
    samples: &[UsageSample],
    cap_bytes: u64,
    now: DateTime<Utc>,
    offset: FixedOffset,
) -> Option<UsageQuotaProgress> {
    let (period_start_local, period_end_local) =
        local_period_bounds(now.with_timezone(&offset), UsagePeriod::Monthly)?;
    let basis = if samples
        .iter()
        .any(|sample| sample.kind == UsageSourceKind::RouterWan)
    {
        UsageQuotaBasis::RouterWan
    } else {
        UsageQuotaBasis::LocalOnly
    };
    let mut used = UsageTotals::default();
    for sample in samples.iter().filter(|sample| match basis {
        UsageQuotaBasis::RouterWan => sample.kind == UsageSourceKind::RouterWan,
        UsageQuotaBasis::LocalOnly => sample.kind == UsageSourceKind::LocalInterface,
    }) {
        used.add_sample(sample);
    }
    Some(UsageQuotaProgress {
        cap_bytes,
        used_bytes: used.total_bytes(),
        period_start: period_start_local.with_timezone(&Utc),
        period_end: period_end_local.with_timezone(&Utc),
        basis,
    })
}

/// Monotonic byte counters observed for one source.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MonotonicCounters {
    pub rx_total: u64,
    pub tx_total: u64,
}

/// UTC bounds of the local-calendar period containing `time`.
#[must_use]
pub fn local_period_range(
    time: DateTime<Utc>,
    period: UsagePeriod,
    offset: FixedOffset,
) -> Option<(DateTime<Utc>, DateTime<Utc>)> {
    let (start, end) = local_period_bounds(time.with_timezone(&offset), period)?;
    Some((start.with_timezone(&Utc), end.with_timezone(&Utc)))
}

/// Delta outcome from feeding one counter reading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageDelta {
    pub kind: UsageSourceKind,
    pub source_id: String,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    /// The counter decreased (reboot, adapter reset) so this reading only
    /// re-establishes a baseline; the interval stays unmeasured.
    pub reset: bool,
}

/// Pure delta engine over monotonic byte counters. Feed it periodic counter
/// readings; it produces per-hour byte totals and tracks session totals.
#[derive(Debug, Default)]
pub struct UsageAccumulator {
    last: BTreeMap<(UsageSourceKind, String), MonotonicCounters>,
    pending: BTreeMap<(DateTime<Utc>, UsageSourceKind, String), (u64, u64)>,
    session: UsageTotals,
}

impl UsageAccumulator {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Records one counter reading and returns the delta since the previous
    /// reading of the same source.
    pub fn feed_counters(
        &mut self,
        at: DateTime<Utc>,
        kind: UsageSourceKind,
        source_id: &str,
        counters: MonotonicCounters,
    ) -> UsageDelta {
        let key = (kind, source_id.to_string());
        let delta = match self.last.get(&key) {
            Some(previous)
                if counters.rx_total >= previous.rx_total
                    && counters.tx_total >= previous.tx_total =>
            {
                let delta = MonotonicCounters {
                    rx_total: counters.rx_total - previous.rx_total,
                    tx_total: counters.tx_total - previous.tx_total,
                };
                let entry = self
                    .pending
                    .entry((usage_hour_start(at), kind, source_id.to_string()))
                    .or_insert((0, 0));
                entry.0 = entry.0.saturating_add(delta.rx_total);
                entry.1 = entry.1.saturating_add(delta.tx_total);
                self.session.rx_bytes = self.session.rx_bytes.saturating_add(delta.rx_total);
                self.session.tx_bytes = self.session.tx_bytes.saturating_add(delta.tx_total);
                UsageDelta {
                    kind,
                    source_id: source_id.to_string(),
                    rx_bytes: delta.rx_total,
                    tx_bytes: delta.tx_total,
                    reset: false,
                }
            }
            Some(_) => UsageDelta {
                kind,
                source_id: source_id.to_string(),
                rx_bytes: 0,
                tx_bytes: 0,
                reset: true,
            },
            None => UsageDelta {
                kind,
                source_id: source_id.to_string(),
                rx_bytes: 0,
                tx_bytes: 0,
                reset: false,
            },
        };
        self.last.insert(key, counters);
        delta
    }

    /// A disabled or disconnected interface must establish a fresh baseline.
    pub fn reset_baselines(&mut self) {
        self.last.clear();
    }

    pub fn retain_interfaces(&mut self, names: &[&str]) {
        self.last.retain(|(kind, name), _| {
            *kind != UsageSourceKind::LocalInterface || names.contains(&name.as_str())
        });
    }

    /// Read pending usage without consuming it until a transaction succeeds.
    pub fn pending_samples(&self) -> Vec<UsageSample> {
        self.pending
            .iter()
            .map(|((bucket_start, kind, id), (rx, tx))| UsageSample {
                bucket_start: *bucket_start,
                kind: *kind,
                source_id: id.clone(),
                rx_bytes: *rx,
                tx_bytes: *tx,
            })
            .collect()
    }

    /// Drains accumulated per-hour totals. Each delta is drained exactly once,
    /// so callers may flush on any cadence and add into the same stored hour.
    pub fn drain_pending(&mut self) -> Vec<UsageSample> {
        std::mem::take(&mut self.pending)
            .into_iter()
            .map(
                |((bucket_start, kind, source_id), (rx_bytes, tx_bytes))| UsageSample {
                    bucket_start,
                    kind,
                    source_id,
                    rx_bytes,
                    tx_bytes,
                },
            )
            .collect()
    }

    #[must_use]
    pub fn has_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    /// Bytes attributed since this accumulator was created.
    #[must_use]
    pub fn session_totals(&self) -> UsageTotals {
        self.session
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Offset, TimeZone};
    use proptest::prelude::*;

    fn utc_offset_hours(hours: i32) -> FixedOffset {
        FixedOffset::east_opt(hours * 3600).unwrap_or(Utc.fix())
    }

    fn sample() -> NetworkSnapshot {
        NetworkSnapshot {
            observed_at: Utc::now(),
            network_profile_id: None,
            session_id: None,
            online: true,
            interface_kind: InterfaceKind::Ethernet,
            interface_label: Some("Ethernet".into()),
            ipv4_available: true,
            ipv6_available: false,
            latency_ms: Some(24.0),
            latency_p95_ms: Some(31.0),
            jitter_ms: Some(4.0),
            packet_loss_percent: Some(0.0),
            dns_latency_ms: Some(19.0),
            http_latency_ms: Some(96.0),
            download_mbps: None,
            upload_mbps: None,
            loaded_latency_ms: None,
            raw_health_score: Some(98.0),
            health_score: Some(96.0),
            condition: ConnectionCondition::Excellent,
            confidence: ConfidenceLevel::High,
            sample_quality: SampleQuality {
                successful_samples: 9,
                attempted_samples: 9,
                independent_targets: 3,
                methods: vec!["tcp".into(), "https".into()],
            },
        }
    }

    #[test]
    fn offline_is_immediate() {
        let output = score_health(
            ScoreInput {
                has_active_interface: false,
                ..ScoreInput::default()
            },
            ScoreConfig::default(),
        );
        assert_eq!(output.condition, ConnectionCondition::Offline);
        assert_eq!(output.raw_score, Some(0.0));
    }

    #[test]
    fn missing_throughput_is_not_invented() {
        let meeting = assess_activity(ActivityKind::VideoMeeting, &sample());
        assert!(!meeting.throughput_measured);
        assert!(
            meeting
                .limiting_factors
                .iter()
                .any(|item| item.metric == "throughput")
        );
    }

    #[test]
    fn fingerprints_are_salted_and_stable() {
        let first = hash_network_fingerprint(b"install-a", &["wifi", "gateway"]);
        let repeated = hash_network_fingerprint(b"install-a", &["wifi", "gateway"]);
        let other = hash_network_fingerprint(b"install-b", &["wifi", "gateway"]);
        assert_eq!(first, repeated);
        assert_ne!(first, other);
        assert_eq!(first.len(), 64);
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

    fn utc_at((year, month, day): (i32, u32, u32), hour: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(year, month, day, hour, 0, 0)
            .single()
            .unwrap_or(DateTime::UNIX_EPOCH)
    }

    #[test]
    fn daily_buckets_follow_local_midnight() {
        // 23:30 UTC on Aug 20 is already Aug 21 in UTC+2.
        let offset = utc_offset_hours(2);
        let at = Utc.with_ymd_and_hms(2026, 8, 20, 23, 30, 0).single();
        let Some(at) = at else {
            return;
        };
        let report = aggregate_usage(
            &[usage_sample(
                at,
                UsageSourceKind::LocalInterface,
                "Wi-Fi",
                1_000,
            )],
            UsagePeriod::Daily,
            at - chrono::Duration::days(1),
            at + chrono::Duration::days(1),
            offset,
        );
        assert_eq!(report.buckets.len(), 1);
        assert_eq!(report.buckets[0].start, utc_at((2026, 8, 20), 22));
        assert_eq!(report.buckets[0].rx_bytes, 1_000);
        assert_eq!(report.buckets[0].covered_hours, 1);
    }

    #[test]
    fn weekly_buckets_start_on_monday() {
        let offset = utc_offset_hours(0);
        // 2026-08-19 is a Wednesday; the bucket must start Monday Aug 17.
        let wednesday = Utc.with_ymd_and_hms(2026, 8, 19, 12, 0, 0).single();
        let monday = Utc.with_ymd_and_hms(2026, 8, 17, 12, 0, 0).single();
        let (Some(wednesday), Some(monday)) = (wednesday, monday) else {
            return;
        };
        let report = aggregate_usage(
            &[
                usage_sample(wednesday, UsageSourceKind::LocalInterface, "eth0", 500),
                usage_sample(monday, UsageSourceKind::LocalInterface, "eth0", 700),
            ],
            UsagePeriod::Weekly,
            monday - chrono::Duration::days(7),
            monday + chrono::Duration::days(7),
            offset,
        );
        assert_eq!(report.buckets.len(), 1);
        assert_eq!(report.buckets[0].start, utc_at((2026, 8, 17), 0));
        assert_eq!(report.buckets[0].rx_bytes, 1_200);
        assert_eq!(report.buckets[0].expected_hours, 24 * 7);
    }

    #[test]
    fn monthly_buckets_split_across_month_boundary() {
        let offset = utc_offset_hours(0);
        let july_end = Utc.with_ymd_and_hms(2026, 7, 31, 23, 30, 0).single();
        let august_start = Utc.with_ymd_and_hms(2026, 8, 1, 0, 30, 0).single();
        let (Some(july_end), Some(august_start)) = (july_end, august_start) else {
            return;
        };
        let report = aggregate_usage(
            &[
                usage_sample(july_end, UsageSourceKind::RouterWan, "wan", 300),
                usage_sample(august_start, UsageSourceKind::RouterWan, "wan", 400),
            ],
            UsagePeriod::Monthly,
            july_end - chrono::Duration::days(2),
            august_start + chrono::Duration::days(2),
            offset,
        );
        assert_eq!(report.buckets.len(), 2);
        assert_eq!(report.buckets[0].rx_bytes, 300);
        assert_eq!(report.buckets[1].rx_bytes, 400);
    }

    #[test]
    fn partial_current_day_reports_partial_expected_hours() {
        let offset = utc_offset_hours(0);
        let noon = Utc.with_ymd_and_hms(2026, 8, 21, 12, 0, 0).single();
        let Some(noon) = noon else {
            return;
        };
        let report = aggregate_usage(
            &[usage_sample(
                noon,
                UsageSourceKind::LocalInterface,
                "eth0",
                10,
            )],
            UsagePeriod::Daily,
            noon - chrono::Duration::hours(6),
            noon,
            offset,
        );
        assert_eq!(report.buckets.len(), 1);
        assert_eq!(report.buckets[0].expected_hours, 6);
        assert_eq!(report.buckets[0].covered_hours, 1);
        assert!((report.buckets[0].coverage().unwrap_or(0.0) - (1.0 / 6.0)).abs() < 1e-9);
    }

    #[test]
    fn missing_hours_stay_absent_not_zero() {
        let offset = utc_offset_hours(0);
        let hour_one = Utc.with_ymd_and_hms(2026, 8, 21, 1, 30, 0).single();
        let hour_five = Utc.with_ymd_and_hms(2026, 8, 21, 5, 30, 0).single();
        let (Some(hour_one), Some(hour_five)) = (hour_one, hour_five) else {
            return;
        };
        let report = aggregate_usage(
            &[
                usage_sample(hour_one, UsageSourceKind::LocalInterface, "eth0", 100),
                usage_sample(hour_five, UsageSourceKind::LocalInterface, "eth0", 200),
            ],
            UsagePeriod::Daily,
            hour_one - chrono::Duration::hours(1),
            hour_five + chrono::Duration::hours(1),
            offset,
        );
        assert_eq!(report.buckets.len(), 1);
        assert_eq!(report.buckets[0].covered_hours, 2);
        // The range spans 00:30–06:30 local time.
        assert_eq!(report.buckets[0].expected_hours, 6);
    }

    #[test]
    fn disabled_intervals_are_not_charged() {
        let mut acc = UsageAccumulator::new();
        let now = Utc::now();
        for value in [10, 20, 1000, 1010] {
            if value == 1000 {
                acc.reset_baselines();
            }
            acc.feed_counters(
                now,
                UsageSourceKind::LocalInterface,
                "nic",
                MonotonicCounters {
                    rx_total: value,
                    tx_total: 0,
                },
            );
        }
        assert_eq!(acc.pending_samples()[0].rx_bytes, 20);
        assert_eq!(acc.pending_samples(), acc.drain_pending());
    }

    #[test]
    fn accumulator_baselines_deltas_resets_and_drains_once() {
        let mut accumulator = UsageAccumulator::new();
        let base = Utc.with_ymd_and_hms(2026, 8, 21, 10, 5, 0).single();
        let Some(base) = base else {
            return;
        };
        let first = accumulator.feed_counters(
            base,
            UsageSourceKind::LocalInterface,
            "Ethernet",
            MonotonicCounters {
                rx_total: 1_000,
                tx_total: 100,
            },
        );
        assert!(!first.reset);
        assert_eq!((first.rx_bytes, first.tx_bytes), (0, 0));
        let second = accumulator.feed_counters(
            base + chrono::Duration::seconds(15),
            UsageSourceKind::LocalInterface,
            "Ethernet",
            MonotonicCounters {
                rx_total: 3_400,
                tx_total: 260,
            },
        );
        assert_eq!((second.rx_bytes, second.tx_bytes), (2_400, 160));
        // Counter went backwards: reboot or adapter reset. No negative delta.
        let reset = accumulator.feed_counters(
            base + chrono::Duration::seconds(30),
            UsageSourceKind::LocalInterface,
            "Ethernet",
            MonotonicCounters {
                rx_total: 50,
                tx_total: 5,
            },
        );
        assert!(reset.reset);
        assert_eq!((reset.rx_bytes, reset.tx_bytes), (0, 0));
        assert!(accumulator.has_pending());
        let drained = accumulator.drain_pending();
        assert_eq!(drained.len(), 1);
        assert_eq!(drained[0].bucket_start, usage_hour_start(base));
        assert_eq!((drained[0].rx_bytes, drained[0].tx_bytes), (2_400, 160));
        assert!(!accumulator.has_pending());
        assert_eq!(accumulator.session_totals().rx_bytes, 2_400);
        // Draining again yields nothing: each delta is stored exactly once.
        assert_eq!(accumulator.drain_pending().len(), 0);
    }

    #[test]
    fn quota_prefers_router_uplink_when_present() {
        let offset = utc_offset_hours(0);
        let now = Utc.with_ymd_and_hms(2026, 8, 21, 9, 0, 0).single();
        let Some(now) = now else {
            return;
        };
        let samples = [
            usage_sample(now, UsageSourceKind::LocalInterface, "eth0", 1_000),
            usage_sample(now, UsageSourceKind::RouterWan, "wan", 9_000),
        ];
        let progress = monthly_quota_progress(&samples, 100_000, now, offset);
        let Some(progress) = progress else {
            return;
        };
        assert_eq!(progress.basis, UsageQuotaBasis::RouterWan);
        assert_eq!(progress.used_bytes, 9_000 + 2_250);
        assert_eq!(progress.period_start, utc_at((2026, 8, 1), 0));
        assert_eq!(progress.period_end, utc_at((2026, 9, 1), 0));
        let local_only = [usage_sample(
            now,
            UsageSourceKind::LocalInterface,
            "eth0",
            1_000,
        )];
        let fallback = monthly_quota_progress(&local_only, 100_000, now, offset);
        assert_eq!(
            fallback.map(|value| value.basis),
            Some(UsageQuotaBasis::LocalOnly)
        );
    }

    proptest! {
        #[test]
        fn scores_stay_bounded(
            latency in 0.0f64..5000.0,
            jitter in 0.0f64..1000.0,
            loss in 0.0f64..100.0,
        ) {
            let result = score_health(ScoreInput {
                has_active_interface: true,
                confirmed_offline: false,
                availability_ratio: Some(1.0),
                packet_loss_percent: Some(loss),
                latency_ms: Some(latency),
                jitter_ms: Some(jitter),
                dns_latency_ms: Some(latency),
                http_latency_ms: Some(latency),
            }, ScoreConfig::default());
            prop_assert!(result.raw_score.is_some_and(|value| (0.0..=100.0).contains(&value)));
        }

        #[test]
        fn more_loss_never_improves_loss_component(low in 0.0f64..99.0, increase in 0.0f64..1.0) {
            let lower = score_health(ScoreInput {
                has_active_interface: true,
                availability_ratio: Some(1.0),
                packet_loss_percent: Some(low),
                latency_ms: Some(20.0),
                ..ScoreInput::default()
            }, ScoreConfig::default());
            let higher = score_health(ScoreInput {
                has_active_interface: true,
                availability_ratio: Some(1.0),
                packet_loss_percent: Some(low + increase),
                latency_ms: Some(20.0),
                ..ScoreInput::default()
            }, ScoreConfig::default());
            prop_assert!(higher.packet_loss_score <= lower.packet_loss_score);
        }
    }
}
