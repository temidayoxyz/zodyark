//! Capability-gated router enhancement boundary. No named hardware support is claimed here.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use thiserror::Error;
use ts_rs::TS;
use url::Url;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub enum RouterCapability {
    Identity,
    WanStatus,
    RadioMetrics,
    BandInformation,
    CellIdentity,
    ConnectedDeviceCount,
    Temperature,
    RestartDetection,
    Alignment,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct RouterIdentity {
    pub adapter_id: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub firmware: Option<String>,
    pub capabilities: Vec<RouterCapability>,
    pub hardware_verified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct RadioMetrics {
    pub observed_at: DateTime<Utc>,
    pub rsrp_dbm: Option<f64>,
    pub rsrq_db: Option<f64>,
    pub sinr_db: Option<f64>,
    pub rssi_dbm: Option<f64>,
    pub band: Option<String>,
    pub cell_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct RouterSnapshot {
    pub observed_at: DateTime<Utc>,
    pub reachable: bool,
    pub identity: RouterIdentity,
    pub radio: Option<RadioMetrics>,
    pub connected_device_count: Option<u32>,
    pub temperature_celsius: Option<f64>,
}

#[derive(Debug, Error)]
pub enum RouterError {
    #[error("router address is invalid: {0}")]
    InvalidAddress(String),
    #[error("router authentication failed")]
    Authentication,
    #[error("router protocol is unsupported")]
    Unsupported,
    #[error("router request timed out")]
    Timeout,
    #[error("router response could not be decoded: {0}")]
    Protocol(String),
}

#[async_trait]
pub trait RouterAdapter: Send + Sync {
    fn id(&self) -> &'static str;
    async fn detect(&self, endpoint: &Url) -> Result<Option<RouterIdentity>, RouterError>;
    async fn authenticate(&self, endpoint: &Url, secret: &str) -> Result<String, RouterError>;
    async fn collect(&self, endpoint: &Url, session: &str) -> Result<RouterSnapshot, RouterError>;
    async fn logout(&self, endpoint: &Url, session: &str) -> Result<(), RouterError>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct RouterProfile {
    pub id: Uuid,
    pub display_name: String,
    pub endpoint: String,
    pub adapter_id: String,
    pub capabilities: Vec<RouterCapability>,
    pub credential_reference: Option<String>,
    pub hardware_verified: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressScope {
    Private,
    Loopback,
    LinkLocal,
    PublicOrUnknown,
}

pub fn validate_router_endpoint(value: &str) -> Result<(Url, AddressScope), RouterError> {
    let url = Url::parse(value).map_err(|error| RouterError::InvalidAddress(error.to_string()))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(RouterError::InvalidAddress(
            "only HTTP and HTTPS are supported".into(),
        ));
    }
    if url.username() != "" || url.password().is_some() {
        return Err(RouterError::InvalidAddress(
            "credentials must not be embedded in the address".into(),
        ));
    }
    let scope = url
        .host_str()
        .and_then(|host| host.parse::<IpAddr>().ok())
        .map_or(AddressScope::PublicOrUnknown, |ip| {
            if ip.is_loopback() {
                AddressScope::Loopback
            } else if is_link_local(ip) {
                AddressScope::LinkLocal
            } else if is_private(ip) {
                AddressScope::Private
            } else {
                AddressScope::PublicOrUnknown
            }
        });
    Ok((url, scope))
}

fn is_link_local(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(value) => value.is_link_local(),
        IpAddr::V6(value) => value.is_unicast_link_local(),
    }
}

fn is_private(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(value) => value.is_private(),
        IpAddr::V6(value) => value.is_unique_local(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_router_address_is_accepted() {
        assert!(matches!(
            validate_router_endpoint("http://192.168.1.1"),
            Ok((_, AddressScope::Private))
        ));
    }

    #[test]
    fn embedded_password_is_rejected() {
        assert!(validate_router_endpoint("http://admin:secret@192.168.1.1").is_err());
    }

    #[test]
    fn unsupported_capability_is_not_implied() {
        let identity = RouterIdentity {
            adapter_id: "fixture".into(),
            manufacturer: None,
            model: None,
            firmware: None,
            capabilities: vec![RouterCapability::Identity],
            hardware_verified: false,
        };
        assert!(
            !identity
                .capabilities
                .contains(&RouterCapability::RadioMetrics)
        );
    }
}
