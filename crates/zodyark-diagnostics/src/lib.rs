//! Deterministic diagnoses. Measurements remain authoritative; language is templated.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
use zodyark_core::{ConnectionCondition, NetworkSnapshot};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub enum DiagnosisType {
    Healthy,
    InsufficientData,
    NoActiveInterface,
    InternetUnavailable,
    LocalGatewayUnreachable,
    CaptivePortalSuspected,
    DnsFailure,
    DnsDegradation,
    HighLatency,
    HighJitter,
    PacketLoss,
    IntermittentConnection,
    RouteInstability,
    BandwidthSaturationSuspected,
    BufferbloatSuspected,
    WeakWifiSignal,
    WeakCellularSignal,
    CellularInterference,
    CellularQualityDegradation,
    ProviderCongestionSuspected,
    RouterUnreachable,
    RouterRestartDetected,
    RouterOverheating,
    NetworkSwitchingFrequently,
    Ipv4Failure,
    Ipv6Failure,
    ProbeTargetFailure,
    VpnPathChange,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub enum Severity {
    Information,
    Warning,
    Major,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
#[serde(untagged)]
pub enum EvidenceValue {
    Number(f64),
    Text(String),
    Boolean(bool),
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct DiagnosisEvidence {
    pub metric: String,
    pub observed_value: EvidenceValue,
    pub comparison: String,
    pub threshold_or_baseline: Option<EvidenceValue>,
    pub observed_at: DateTime<Utc>,
    pub source: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub enum RecommendationRisk {
    None,
    Low,
    RequiresCare,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct Recommendation {
    pub id: String,
    pub title: String,
    pub description: String,
    pub action_kind: String,
    pub risk: RecommendationRisk,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct Diagnosis {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
    pub diagnosis_type: DiagnosisType,
    pub severity: Severity,
    pub confidence: f64,
    pub title: String,
    pub explanation: String,
    pub evidence: Vec<DiagnosisEvidence>,
    pub recommendations: Vec<Recommendation>,
    pub is_active: bool,
    pub contributing_factors: Vec<DiagnosisType>,
    pub limitation: String,
}

fn evidence(
    snapshot: &NetworkSnapshot,
    metric: &str,
    value: EvidenceValue,
    threshold: Option<EvidenceValue>,
) -> DiagnosisEvidence {
    DiagnosisEvidence {
        metric: metric.into(),
        observed_value: value,
        comparison: threshold
            .as_ref()
            .map_or("observed".into(), |_| "above".into()),
        threshold_or_baseline: threshold,
        observed_at: snapshot.observed_at,
        source: "universal_probe".into(),
    }
}

fn recommendation(id: &str, title: &str, description: &str) -> Recommendation {
    Recommendation {
        id: id.into(),
        title: title.into(),
        description: description.into(),
        action_kind: "guidance".into(),
        risk: RecommendationRisk::None,
    }
}

/// Returns one primary cause with non-contradictory contributing factors.
#[must_use]
pub fn diagnose(snapshot: &NetworkSnapshot) -> Diagnosis {
    let confidence = snapshot.sample_quality.confidence_ratio();
    let base = |kind, severity, title: &str, explanation: &str| Diagnosis {
        id: Uuid::new_v4(),
        created_at: snapshot.observed_at,
        diagnosis_type: kind,
        severity,
        confidence,
        title: title.into(),
        explanation: explanation.into(),
        evidence: Vec::new(),
        recommendations: Vec::new(),
        is_active: true,
        contributing_factors: Vec::new(),
        limitation: "End-device measurements cannot identify every upstream cause with certainty."
            .into(),
    };

    if snapshot.interface_kind == zodyark_core::InterfaceKind::Loopback
        || (!snapshot.ipv4_available && !snapshot.ipv6_available && !snapshot.online)
    {
        let mut result = base(
            DiagnosisType::NoActiveInterface,
            Severity::Critical,
            "No active network connection",
            "Zodyark cannot find an eligible network interface with an internet route.",
        );
        result.evidence.push(evidence(
            snapshot,
            "active_interface",
            EvidenceValue::Boolean(false),
            Some(EvidenceValue::Boolean(true)),
        ));
        result.recommendations.push(recommendation(
            "check-connection",
            "Check Wi-Fi or Ethernet",
            "Connect to a network, then run the connection test again.",
        ));
        return result;
    }

    if !snapshot.online || snapshot.condition == ConnectionCondition::Offline {
        let mut result = base(
            DiagnosisType::InternetUnavailable,
            Severity::Critical,
            "The internet is not reachable",
            "Independent remote checks failed together. This is broader than one unavailable test target.",
        );
        result.evidence.push(evidence(
            snapshot,
            "independent_targets",
            EvidenceValue::Number(f64::from(snapshot.sample_quality.independent_targets)),
            Some(EvidenceValue::Number(2.0)),
        ));
        result.recommendations.push(recommendation(
            "check-router",
            "Check the local connection first",
            "Confirm the router has power and try another device before contacting the provider.",
        ));
        return result;
    }

    if snapshot.dns_latency_ms.is_none() && snapshot.http_latency_ms.is_some() {
        let mut result = base(
            DiagnosisType::DnsFailure,
            Severity::Major,
            "Name lookups are failing",
            "The internet path responds, but configured DNS lookups did not complete.",
        );
        result.evidence.push(evidence(
            snapshot,
            "dns",
            EvidenceValue::Text("failed".into()),
            None,
        ));
        result.recommendations.push(recommendation(
            "retry-dns",
            "Retry the connection test",
            "If this persists across devices, restart the router or try a trusted DNS resolver.",
        ));
        return result;
    }

    let loss = snapshot.packet_loss_percent.unwrap_or(0.0);
    let jitter = snapshot.jitter_ms.unwrap_or(0.0);
    let latency = snapshot.latency_ms.unwrap_or(0.0);
    let dns = snapshot.dns_latency_ms.unwrap_or(0.0);
    let loaded_delta = snapshot
        .loaded_latency_ms
        .zip(snapshot.latency_ms)
        .map_or(0.0, |(loaded, unloaded)| loaded - unloaded);

    if loss >= 3.0 {
        let mut result = base(
            DiagnosisType::PacketLoss,
            if loss >= 10.0 {
                Severity::Major
            } else {
                Severity::Warning
            },
            "Packet loss is disrupting the connection",
            "Repeated requests are failing. Calls, meetings, and games may cut out even when average speed looks adequate.",
        );
        result.evidence.push(evidence(
            snapshot,
            "packet_loss_percent",
            EvidenceValue::Number(loss),
            Some(EvidenceValue::Number(3.0)),
        ));
        if jitter >= 30.0 {
            result.contributing_factors.push(DiagnosisType::HighJitter);
        }
        result.recommendations.push(recommendation(
            "compare-ethernet",
            "Separate Wi-Fi from the internet path",
            "Move closer to the router or compare with Ethernet if available.",
        ));
        return result;
    }

    if loaded_delta >= 100.0 {
        let mut result = base(
            DiagnosisType::BufferbloatSuspected,
            Severity::Warning,
            "The connection slows sharply under load",
            "Loaded latency is much higher than idle latency. The evidence suggests queueing delay, often called bufferbloat.",
        );
        result.evidence.push(evidence(
            snapshot,
            "loaded_latency_increase_ms",
            EvidenceValue::Number(loaded_delta),
            Some(EvidenceValue::Number(100.0)),
        ));
        result.recommendations.push(recommendation(
            "reduce-load",
            "Reduce competing uploads",
            "Pause large backups or uploads during calls, then compare again.",
        ));
        return result;
    }

    if jitter >= 30.0 {
        let mut result = base(
            DiagnosisType::HighJitter,
            Severity::Warning,
            "Response times are uneven",
            "The connection is reachable, but timing varies enough to affect calls and games.",
        );
        result.evidence.push(evidence(
            snapshot,
            "jitter_ms",
            EvidenceValue::Number(jitter),
            Some(EvidenceValue::Number(30.0)),
        ));
        return result;
    }

    if latency >= 180.0 {
        let mut result = base(
            DiagnosisType::HighLatency,
            Severity::Warning,
            "The connection is responding slowly",
            "Round-trip response time is high enough to make interactive work feel delayed.",
        );
        result.evidence.push(evidence(
            snapshot,
            "latency_ms",
            EvidenceValue::Number(latency),
            Some(EvidenceValue::Number(180.0)),
        ));
        return result;
    }

    if dns >= 300.0 {
        let mut result = base(
            DiagnosisType::DnsDegradation,
            Severity::Warning,
            "Websites may start slowly",
            "DNS lookups are taking longer than expected even though the connection remains reachable.",
        );
        result.evidence.push(evidence(
            snapshot,
            "dns_latency_ms",
            EvidenceValue::Number(dns),
            Some(EvidenceValue::Number(300.0)),
        ));
        return result;
    }

    if snapshot.health_score.is_none() {
        return base(
            DiagnosisType::InsufficientData,
            Severity::Information,
            "Gathering enough evidence",
            "Zodyark needs a few successful checks before it can explain this connection reliably.",
        );
    }

    let mut result = base(
        DiagnosisType::Healthy,
        Severity::Information,
        "Your connection is stable",
        "Independent checks agree and no current measurement is outside the configured usability thresholds.",
    );
    result.is_active = false;
    result.limitation =
        "Brief problems between probe cycles may not appear in the current snapshot.".into();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use zodyark_core::{ConfidenceLevel, InterfaceKind, SampleQuality};

    fn snapshot() -> NetworkSnapshot {
        NetworkSnapshot {
            observed_at: Utc::now(),
            network_profile_id: None,
            session_id: None,
            online: true,
            interface_kind: InterfaceKind::Wifi,
            interface_label: None,
            ipv4_available: true,
            ipv6_available: false,
            latency_ms: Some(30.0),
            latency_p95_ms: Some(35.0),
            jitter_ms: Some(5.0),
            packet_loss_percent: Some(0.0),
            dns_latency_ms: Some(20.0),
            http_latency_ms: Some(90.0),
            download_mbps: None,
            upload_mbps: None,
            loaded_latency_ms: None,
            raw_health_score: Some(95.0),
            health_score: Some(94.0),
            condition: ConnectionCondition::Excellent,
            confidence: ConfidenceLevel::High,
            sample_quality: SampleQuality {
                successful_samples: 6,
                attempted_samples: 6,
                independent_targets: 3,
                methods: vec!["tcp".into()],
            },
        }
    }

    #[test]
    fn dns_failure_precedes_slow_browsing() {
        let mut value = snapshot();
        value.dns_latency_ms = None;
        value.latency_ms = Some(500.0);
        assert_eq!(diagnose(&value).diagnosis_type, DiagnosisType::DnsFailure);
    }

    #[test]
    fn packet_loss_can_include_jitter_as_contributor() {
        let mut value = snapshot();
        value.packet_loss_percent = Some(8.0);
        value.jitter_ms = Some(55.0);
        let result = diagnose(&value);
        assert_eq!(result.diagnosis_type, DiagnosisType::PacketLoss);
        assert!(
            result
                .contributing_factors
                .contains(&DiagnosisType::HighJitter)
        );
    }

    #[test]
    fn loaded_latency_detects_bufferbloat() {
        let mut value = snapshot();
        value.loaded_latency_ms = Some(180.0);
        assert_eq!(
            diagnose(&value).diagnosis_type,
            DiagnosisType::BufferbloatSuspected
        );
    }
}
