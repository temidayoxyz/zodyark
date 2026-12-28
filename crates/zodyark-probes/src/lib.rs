//! Unprivileged, cancellable connectivity probes with independent-target quorum.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use futures::future::join_all;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::{
    net::IpAddr,
    time::{Duration, Instant},
};
use thiserror::Error;
use tokio::{
    net::{TcpStream, UdpSocket, lookup_host},
    time::timeout,
};
use tokio_util::sync::CancellationToken;
use url::Url;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProbeKind {
    Interface,
    Dns,
    Tcp,
    Https,
    CaptivePortal,
    SmallTransfer,
}

#[derive(Debug, Clone)]
pub struct ProbeContext {
    pub timeout: Duration,
    pub cancellation: CancellationToken,
    pub user_agent: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProbeObservation {
    pub probe_id: String,
    pub kind: ProbeKind,
    pub observed_at: DateTime<Utc>,
    pub success: bool,
    pub latency_ms: Option<f64>,
    pub bytes_transferred: u64,
    pub method: String,
    pub detail: Option<String>,
}

#[derive(Debug, Error)]
pub enum ProbeError {
    #[error("probe timed out")]
    Timeout,
    #[error("probe was cancelled")]
    Cancelled,
    #[error("DNS lookup failed: {0}")]
    Dns(String),
    #[error("TCP connection failed: {0}")]
    Tcp(String),
    #[error("HTTP request failed: {0}")]
    Http(String),
    #[error("invalid probe target: {0}")]
    InvalidTarget(String),
}

#[async_trait]
pub trait Probe: Send + Sync {
    fn id(&self) -> &'static str;
    fn kind(&self) -> ProbeKind;
    async fn execute(&self, context: &ProbeContext) -> Result<ProbeObservation, ProbeError>;
}

/// Infers an active default route without shelling out or requiring privileges.
pub async fn active_local_address(duration: Duration) -> Option<IpAddr> {
    let socket = timeout(duration, UdpSocket::bind("0.0.0.0:0"))
        .await
        .ok()?
        .ok()?;
    timeout(duration, socket.connect("1.1.1.1:443"))
        .await
        .ok()?
        .ok()?;
    let address = socket.local_addr().ok()?.ip();
    (!address.is_loopback() && !address.is_unspecified()).then_some(address)
}

#[derive(Debug, Clone)]
pub struct DnsProbe {
    pub hostname: String,
}

#[async_trait]
impl Probe for DnsProbe {
    fn id(&self) -> &'static str {
        "dns-resolution"
    }
    fn kind(&self) -> ProbeKind {
        ProbeKind::Dns
    }
    async fn execute(&self, context: &ProbeContext) -> Result<ProbeObservation, ProbeError> {
        if context.cancellation.is_cancelled() {
            return Err(ProbeError::Cancelled);
        }
        let started = Instant::now();
        let addresses = timeout(context.timeout, lookup_host((self.hostname.as_str(), 443)))
            .await
            .map_err(|_| ProbeError::Timeout)?
            .map_err(|error| ProbeError::Dns(error.to_string()))?;
        let count = addresses.count();
        Ok(ProbeObservation {
            probe_id: self.id().into(),
            kind: self.kind(),
            observed_at: Utc::now(),
            success: count > 0,
            latency_ms: Some(started.elapsed().as_secs_f64() * 1000.0),
            bytes_transferred: 0,
            method: "system_resolver".into(),
            detail: Some(format!("{count} addresses")),
        })
    }
}

#[derive(Debug, Clone)]
pub struct TcpProbe {
    pub host: String,
    pub port: u16,
    pub target_id: String,
}

#[async_trait]
impl Probe for TcpProbe {
    fn id(&self) -> &'static str {
        "tcp-connect"
    }
    fn kind(&self) -> ProbeKind {
        ProbeKind::Tcp
    }
    async fn execute(&self, context: &ProbeContext) -> Result<ProbeObservation, ProbeError> {
        if context.cancellation.is_cancelled() {
            return Err(ProbeError::Cancelled);
        }
        let started = Instant::now();
        let mut addresses = timeout(
            context.timeout,
            lookup_host((self.host.as_str(), self.port)),
        )
        .await
        .map_err(|_| ProbeError::Timeout)?
        .map_err(|error| ProbeError::Dns(error.to_string()))?;
        let address = addresses
            .next()
            .ok_or_else(|| ProbeError::Dns("no addresses".into()))?;
        timeout(context.timeout, TcpStream::connect(address))
            .await
            .map_err(|_| ProbeError::Timeout)?
            .map_err(|error| ProbeError::Tcp(error.to_string()))?;
        Ok(ProbeObservation {
            probe_id: format!("{}:{}", self.id(), self.target_id),
            kind: self.kind(),
            observed_at: Utc::now(),
            success: true,
            latency_ms: Some(started.elapsed().as_secs_f64() * 1000.0),
            bytes_transferred: 0,
            method: "tcp_connect".into(),
            detail: Some(address.ip().to_string()),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProbeTarget {
    pub id: String,
    pub organization: String,
    pub url: String,
    pub enabled: bool,
}

impl ProbeTarget {
    pub fn parsed_url(&self) -> Result<Url, ProbeError> {
        let parsed =
            Url::parse(&self.url).map_err(|error| ProbeError::InvalidTarget(error.to_string()))?;
        if parsed.scheme() != "https" {
            return Err(ProbeError::InvalidTarget("HTTPS is required".into()));
        }
        Ok(parsed)
    }
}

#[must_use]
pub fn default_targets() -> Vec<ProbeTarget> {
    vec![
        ProbeTarget {
            id: "cloudflare".into(),
            organization: "Cloudflare".into(),
            url: "https://www.cloudflare.com/cdn-cgi/trace".into(),
            enabled: true,
        },
        ProbeTarget {
            id: "google".into(),
            organization: "Google".into(),
            url: "https://www.google.com/generate_204".into(),
            enabled: true,
        },
        ProbeTarget {
            id: "microsoft".into(),
            organization: "Microsoft".into(),
            url: "https://www.msftconnecttest.com/connecttest.txt".into(),
            enabled: true,
        },
    ]
}

#[derive(Clone)]
pub struct ProbeRunner {
    client: Client,
}

impl ProbeRunner {
    pub fn new(timeout_duration: Duration) -> Result<Self, ProbeError> {
        let client = Client::builder()
            .timeout(timeout_duration)
            .redirect(reqwest::redirect::Policy::limited(3))
            .user_agent(concat!(
                "Zodyark/",
                env!("CARGO_PKG_VERSION"),
                " connection-health-probe"
            ))
            .build()
            .map_err(|error| ProbeError::Http(error.to_string()))?;
        Ok(Self { client })
    }

    pub async fn run_https(
        &self,
        target: ProbeTarget,
        context: &ProbeContext,
    ) -> Result<ProbeObservation, ProbeError> {
        if context.cancellation.is_cancelled() {
            return Err(ProbeError::Cancelled);
        }
        let url = target.parsed_url()?;
        let started = Instant::now();
        let response = tokio::select! {
            () = context.cancellation.cancelled() => return Err(ProbeError::Cancelled),
            value = timeout(context.timeout, self.client.get(url).header("Accept", "text/plain,*/*;q=0.1").send()) => {
                value.map_err(|_| ProbeError::Timeout)?.map_err(|error| ProbeError::Http(error.to_string()))?
            }
        };
        let status = response.status();
        let bytes = timeout(context.timeout, response.bytes())
            .await
            .map_err(|_| ProbeError::Timeout)?
            .map_err(|error| ProbeError::Http(error.to_string()))?;
        Ok(ProbeObservation {
            probe_id: format!("https:{}", target.id),
            kind: ProbeKind::Https,
            observed_at: Utc::now(),
            success: status.is_success() || status.is_redirection(),
            latency_ms: Some(started.elapsed().as_secs_f64() * 1000.0),
            bytes_transferred: u64::try_from(bytes.len()).unwrap_or(u64::MAX),
            method: "https_get".into(),
            detail: Some(status.as_u16().to_string()),
        })
    }

    pub async fn run_quorum(
        &self,
        targets: &[ProbeTarget],
        context: &ProbeContext,
    ) -> QuorumResult {
        let probes = targets
            .iter()
            .filter(|target| target.enabled)
            .cloned()
            .map(|target| self.run_https(target, context));
        let results = join_all(probes).await;
        QuorumResult::from_results(results)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QuorumResult {
    pub online: bool,
    pub successes: u32,
    pub attempts: u32,
    pub observations: Vec<ProbeObservation>,
    pub errors: Vec<String>,
}

impl QuorumResult {
    fn from_results(results: Vec<Result<ProbeObservation, ProbeError>>) -> Self {
        let attempts = u32::try_from(results.len()).unwrap_or(u32::MAX);
        let mut observations = Vec::new();
        let mut errors = Vec::new();
        for result in results {
            match result {
                Ok(value) => observations.push(value),
                Err(error) => errors.push(error.to_string()),
            }
        }
        let successes = u32::try_from(observations.iter().filter(|item| item.success).count())
            .unwrap_or(u32::MAX);
        let required = if attempts >= 3 { 2 } else { 1 };
        Self {
            online: successes >= required,
            successes,
            attempts,
            observations,
            errors,
        }
    }
}

/// Robust median and median absolute deviation-based jitter.
#[must_use]
pub fn summarize_latency(values: &[f64]) -> (Option<f64>, Option<f64>) {
    if values.is_empty() {
        return (None, None);
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let median = sorted[sorted.len() / 2];
    let mut deviations = values
        .iter()
        .map(|value| (value - median).abs())
        .collect::<Vec<_>>();
    deviations.sort_by(f64::total_cmp);
    (Some(median), Some(deviations[deviations.len() / 2]))
}

/// Reserved for a future user-configured throughput service; never silently uses public bulk endpoints.
#[async_trait]
pub trait ThroughputProvider: Send + Sync {
    fn id(&self) -> &str;
    async fn run_test(
        &self,
        estimated_bytes: u64,
        cancellation: CancellationToken,
    ) -> Result<ThroughputResult, ProbeError>;
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ThroughputResult {
    pub download_mbps: Option<f64>,
    pub upload_mbps: Option<f64>,
    pub unloaded_latency_ms: Option<f64>,
    pub loaded_latency_ms: Option<f64>,
    pub duration_ms: u64,
    pub bytes_transferred: u64,
    pub provider: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_of_three_is_not_quorum() {
        let ok = ProbeObservation {
            probe_id: "a".into(),
            kind: ProbeKind::Https,
            observed_at: Utc::now(),
            success: true,
            latency_ms: Some(10.0),
            bytes_transferred: 0,
            method: "test".into(),
            detail: None,
        };
        let result = QuorumResult::from_results(vec![
            Ok(ok),
            Err(ProbeError::Timeout),
            Err(ProbeError::Timeout),
        ]);
        assert!(!result.online);
    }

    #[test]
    fn two_independent_successes_form_quorum() {
        let make = |id: &str| ProbeObservation {
            probe_id: id.into(),
            kind: ProbeKind::Https,
            observed_at: Utc::now(),
            success: true,
            latency_ms: Some(10.0),
            bytes_transferred: 0,
            method: "test".into(),
            detail: None,
        };
        let result = QuorumResult::from_results(vec![
            Ok(make("a")),
            Ok(make("b")),
            Err(ProbeError::Timeout),
        ]);
        assert!(result.online);
    }

    #[test]
    fn targets_require_https() {
        let target = ProbeTarget {
            id: "bad".into(),
            organization: "Test".into(),
            url: "http://example.com".into(),
            enabled: true,
        };
        assert!(target.parsed_url().is_err());
    }
}
