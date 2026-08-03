//! Fixture-driven simulator inputs. This crate is only linked in test or explicit development builds.

use chrono::{DateTime, Utc};
use zodyark_core::{
    ConfidenceLevel, ConnectionCondition, InterfaceKind, NetworkSnapshot, SampleQuality,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scenario {
    HealthyFibre,
    SlowStableSatellite,
    HighPacketLoss,
    DnsFailure,
    EveningCongestion,
    RouterUnreachable,
    StrongRsrpPoorSinr,
    WeakCellularSignal,
    Bufferbloat,
    IntermittentOutage,
    NetworkSwitch,
    Recovery,
    ForecastLearning,
    RecurringForecast,
}

#[must_use]
pub fn snapshot(scenario: Scenario, observed_at: DateTime<Utc>) -> NetworkSnapshot {
    let (online, interface, latency, jitter, loss, dns, http, loaded, score, condition) =
        match scenario {
            Scenario::HealthyFibre | Scenario::Recovery => (
                true,
                InterfaceKind::Ethernet,
                Some(18.0),
                Some(2.0),
                Some(0.0),
                Some(16.0),
                Some(75.0),
                None,
                Some(97.0),
                ConnectionCondition::Excellent,
            ),
            Scenario::SlowStableSatellite => (
                true,
                InterfaceKind::Satellite,
                Some(620.0),
                Some(12.0),
                Some(0.5),
                Some(70.0),
                Some(720.0),
                None,
                Some(47.0),
                ConnectionCondition::Poor,
            ),
            Scenario::HighPacketLoss | Scenario::IntermittentOutage => (
                true,
                InterfaceKind::Wifi,
                Some(95.0),
                Some(48.0),
                Some(12.0),
                Some(45.0),
                Some(230.0),
                None,
                Some(31.0),
                ConnectionCondition::Poor,
            ),
            Scenario::DnsFailure => (
                true,
                InterfaceKind::Wifi,
                Some(40.0),
                Some(6.0),
                Some(0.0),
                None,
                Some(140.0),
                None,
                Some(52.0),
                ConnectionCondition::Fair,
            ),
            Scenario::EveningCongestion => (
                true,
                InterfaceKind::Cellular,
                Some(210.0),
                Some(51.0),
                Some(4.0),
                Some(90.0),
                Some(680.0),
                None,
                Some(38.0),
                ConnectionCondition::Poor,
            ),
            Scenario::Bufferbloat => (
                true,
                InterfaceKind::Wifi,
                Some(28.0),
                Some(7.0),
                Some(0.0),
                Some(22.0),
                Some(115.0),
                Some(260.0),
                Some(74.0),
                ConnectionCondition::Good,
            ),
            Scenario::RouterUnreachable
            | Scenario::StrongRsrpPoorSinr
            | Scenario::WeakCellularSignal
            | Scenario::NetworkSwitch
            | Scenario::ForecastLearning
            | Scenario::RecurringForecast => (
                true,
                InterfaceKind::Cellular,
                Some(65.0),
                Some(14.0),
                Some(1.0),
                Some(35.0),
                Some(180.0),
                None,
                Some(76.0),
                ConnectionCondition::Good,
            ),
        };
    NetworkSnapshot {
        observed_at,
        network_profile_id: None,
        session_id: None,
        online,
        interface_kind: interface,
        interface_label: Some(format!("Fixture {scenario:?}")),
        ipv4_available: true,
        ipv6_available: false,
        latency_ms: latency,
        latency_p95_ms: latency.map(|value| value * 1.2),
        jitter_ms: jitter,
        packet_loss_percent: loss,
        dns_latency_ms: dns,
        http_latency_ms: http,
        download_mbps: None,
        upload_mbps: None,
        loaded_latency_ms: loaded,
        raw_health_score: score,
        health_score: score,
        condition,
        confidence: ConfidenceLevel::High,
        sample_quality: SampleQuality {
            successful_samples: 8,
            attempted_samples: 9,
            independent_targets: 3,
            methods: vec!["fixture".into()],
        },
    }
}
