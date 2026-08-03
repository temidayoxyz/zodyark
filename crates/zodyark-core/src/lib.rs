//! Pure domain types and deterministic scoring for Zodyark.

use chrono::{DateTime, Utc};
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

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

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
