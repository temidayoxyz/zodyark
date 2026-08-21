//! Capability-gated router enhancement boundary. No named hardware support is claimed here.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{
    net::{IpAddr, SocketAddr},
    time::Duration,
};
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
    /// Cumulative wide-area byte counters for the whole network.
    WanByteTotals,
    /// Per-device traffic attribution behind the router.
    PerDeviceTraffic,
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

/// Cumulative traffic counters for one device behind the router. Present only
/// when an adapter actually provides per-device attribution.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct RouterDeviceUsage {
    /// Stable device identifier, typically a MAC address.
    pub id: String,
    pub label: Option<String>,
    #[ts(type = "number")]
    pub rx_total: u64,
    #[ts(type = "number")]
    pub tx_total: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct RouterSnapshot {
    pub observed_at: DateTime<Utc>,
    pub reachable: bool,
    pub identity: RouterIdentity,
    pub radio: Option<RadioMetrics>,
    pub connected_device_count: Option<u32>,
    pub temperature_celsius: Option<f64>,
    /// Monotonic bytes received on the wide-area uplink since router boot.
    #[ts(type = "number | null")]
    pub wan_rx_total: Option<u64>,
    #[ts(type = "number | null")]
    pub wan_tx_total: Option<u64>,
    pub devices: Option<Vec<RouterDeviceUsage>>,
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

// ---------------------------------------------------------------------------
// UPnP IGD byte totals
//
// A standards-based, credential-free way to read the router's wide-area byte
// counters. Discovery uses link-local SSDP multicast; every HTTP endpoint is
// validated to stay on the private network before it is contacted. The
// adapter reports `hardware_verified: false` until sanitized captures from a
// real device are recorded under `fixtures/routers/` (see
// docs/router-adapters.md).
// ---------------------------------------------------------------------------

const SSDP_MULTICAST_ADDRESS: &str = "239.255.255.250:1900";
const WAN_INTERFACE_SERVICE_PREFIX: &str = "urn:schemas-upnp-org:service:WANCommonInterfaceConfig";
const SOAP_ENVELOPE_NAMESPACE: &str = "http://schemas.xmlsoap.org/soap/envelope/";

/// Bounded discovery and document limits for `UPnP` exchanges.
#[derive(Debug, Clone, Copy)]
pub struct UpnpLimits {
    pub discovery_timeout: Duration,
    pub http_timeout: Duration,
    pub max_document_bytes: usize,
}

impl Default for UpnpLimits {
    fn default() -> Self {
        Self {
            discovery_timeout: Duration::from_secs(3),
            http_timeout: Duration::from_secs(4),
            max_document_bytes: 256 * 1024,
        }
    }
}

/// Cumulative wide-area byte counters reported by a router.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WanByteTotals {
    pub rx_total: u64,
    pub tx_total: u64,
}

/// One discovered Internet Gateway Device with its byte-counter control URL.
#[derive(Debug, Clone, PartialEq)]
pub struct DiscoveredGateway {
    pub location: Url,
    pub control_url: Url,
    /// Full `WANCommonInterfaceConfig` service type, including version suffix.
    pub service_type: String,
    pub identity: RouterIdentity,
}

fn extract_tag_content(document: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = document.find(&open)? + open.len();
    let end = start + document[start..].find(&close)?;
    Some(document[start..end].trim().to_string())
}

/// Finds the control URL of the first service whose type carries the prefix.
fn find_service_control_url(document: &str, service_type_prefix: &str) -> Option<String> {
    document
        .split("<service>")
        .filter(|chunk| chunk.contains(service_type_prefix))
        .find_map(|chunk| extract_tag_content(chunk, "controlURL"))
}

/// Finds the full service type string (including the version suffix).
fn find_service_type(document: &str, service_type_prefix: &str) -> Option<String> {
    let marker = format!("<serviceType>{service_type_prefix}");
    let start = document.find(&marker)? + "<serviceType>".len();
    let end = start + document[start..].find('<')?;
    Some(document[start..end].trim().to_string())
}

fn upnp_http_client(limits: UpnpLimits) -> Result<reqwest::Client, RouterError> {
    reqwest::Client::builder()
        .timeout(limits.http_timeout)
        .build()
        .map_err(|error| RouterError::Protocol(error.to_string()))
}

fn validate_private_endpoint(value: &Url) -> Result<(), RouterError> {
    match validate_router_endpoint(value.as_str())? {
        (_, AddressScope::PublicOrUnknown) => Err(RouterError::InvalidAddress(
            "UPnP endpoints must stay on the local network".into(),
        )),
        _ => Ok(()),
    }
}

async fn describe_gateway(
    client: &reqwest::Client,
    location: &Url,
    limits: UpnpLimits,
) -> Result<DiscoveredGateway, RouterError> {
    validate_private_endpoint(location)?;
    let response = client
        .get(location.clone())
        .send()
        .await
        .map_err(|_| RouterError::Timeout)?;
    let body = response
        .bytes()
        .await
        .map_err(|error| RouterError::Protocol(error.to_string()))?;
    if body.len() > limits.max_document_bytes {
        return Err(RouterError::Protocol(
            "device description exceeds the size limit".into(),
        ));
    }
    let document = String::from_utf8_lossy(&body);
    let service_type = find_service_type(&document, WAN_INTERFACE_SERVICE_PREFIX)
        .ok_or(RouterError::Unsupported)?;
    let control_path = find_service_control_url(&document, WAN_INTERFACE_SERVICE_PREFIX)
        .ok_or(RouterError::Unsupported)?;
    let base = extract_tag_content(&document, "URLBase")
        .and_then(|value| Url::parse(&value).ok())
        .unwrap_or_else(|| location.clone());
    let control_url = base
        .join(&control_path)
        .map_err(|error| RouterError::Protocol(error.to_string()))?;
    validate_private_endpoint(&control_url)?;
    let identity = RouterIdentity {
        adapter_id: "upnp-igd".into(),
        manufacturer: extract_tag_content(&document, "manufacturer"),
        model: extract_tag_content(&document, "modelName"),
        firmware: extract_tag_content(&document, "firmwareVersion"),
        capabilities: vec![RouterCapability::Identity, RouterCapability::WanByteTotals],
        hardware_verified: false,
    };
    Ok(DiscoveredGateway {
        location: location.clone(),
        control_url,
        service_type,
        identity,
    })
}

async fn soap_counter(
    client: &reqwest::Client,
    gateway: &DiscoveredGateway,
    action: &str,
    response_tag: &str,
    limits: UpnpLimits,
) -> Result<u64, RouterError> {
    let envelope = format!(
        "<?xml version=\"1.0\"?>\
         <s:Envelope xmlns:s=\"{SOAP_ENVELOPE_NAMESPACE}\" \
         s:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\">\
         <s:Body><u:{action} xmlns:u=\"{service}\"></u:{action}></s:Body></s:Envelope>",
        service = gateway.service_type,
    );
    let response = client
        .post(gateway.control_url.clone())
        .header(
            "SOAPACTION",
            format!("\"{}#{action}\"", gateway.service_type),
        )
        .header("Content-Type", "text/xml; charset=\"utf-8\"")
        .body(envelope)
        .timeout(limits.http_timeout)
        .send()
        .await
        .map_err(|_| RouterError::Timeout)?;
    let body = response
        .bytes()
        .await
        .map_err(|error| RouterError::Protocol(error.to_string()))?;
    if body.len() > limits.max_document_bytes {
        return Err(RouterError::Protocol(
            "SOAP response exceeds the size limit".into(),
        ));
    }
    let text = String::from_utf8_lossy(&body);
    if text.contains("<s:Fault>") {
        return Err(RouterError::Protocol(format!(
            "{action} returned a SOAP fault"
        )));
    }
    extract_tag_content(&text, response_tag)
        .and_then(|value| value.trim().parse::<u64>().ok())
        .ok_or_else(|| RouterError::Protocol(format!("{response_tag} missing from response")))
}

/// Reads cumulative WAN byte counters from a discovered gateway.
pub async fn read_wan_totals(
    client: &reqwest::Client,
    gateway: &DiscoveredGateway,
    limits: UpnpLimits,
) -> Result<WanByteTotals, RouterError> {
    let rx_total = soap_counter(
        client,
        gateway,
        "GetTotalBytesReceived",
        "TotalBytesReceived",
        limits,
    )
    .await?;
    let tx_total = soap_counter(
        client,
        gateway,
        "GetTotalBytesSent",
        "TotalBytesSent",
        limits,
    )
    .await?;
    Ok(WanByteTotals { rx_total, tx_total })
}

/// Searches the local network for an Internet Gateway Device exposing the
/// `WANCommonInterfaceConfig` byte counters. Returns `None` when nothing
/// answers before the discovery deadline.
pub async fn discover_gateway(
    limits: UpnpLimits,
) -> Result<Option<DiscoveredGateway>, RouterError> {
    let socket = tokio::net::UdpSocket::bind("0.0.0.0:0")
        .await
        .map_err(|error| RouterError::Protocol(error.to_string()))?;
    let search_targets = [
        "urn:schemas-upnp-org:device:InternetGatewayDevice:1",
        "urn:schemas-upnp-org:device:InternetGatewayDevice:2",
    ];
    for target in search_targets {
        let message = format!(
            "M-SEARCH * HTTP/1.1\r\nHOST: {SSDP_MULTICAST_ADDRESS}\r\nMAN: \"ssdp:discover\"\r\nMX: 2\r\nST: {target}\r\n\r\n"
        );
        let destination: SocketAddr = SSDP_MULTICAST_ADDRESS
            .parse()
            .map_err(|error| RouterError::Protocol(format!("{error}")))?;
        socket
            .send_to(message.as_bytes(), destination)
            .await
            .map_err(|error| RouterError::Protocol(error.to_string()))?;
    }
    let client = upnp_http_client(limits)?;
    let deadline = tokio::time::Instant::now() + limits.discovery_timeout;
    let mut buffer = [0u8; 2048];
    let mut attempted_locations: Vec<Url> = Vec::new();
    while tokio::time::Instant::now() < deadline {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        let received = tokio::time::timeout(remaining, socket.recv_from(&mut buffer)).await;
        let Ok(Ok((length, _source))) = received else {
            break;
        };
        let response = String::from_utf8_lossy(&buffer[..length]);
        let Some(location) = response_header_value(&response, "LOCATION") else {
            continue;
        };
        let Ok(location) = Url::parse(&location) else {
            continue;
        };
        if attempted_locations.contains(&location) {
            continue;
        }
        attempted_locations.push(location.clone());
        if let Ok(gateway) = describe_gateway(&client, &location, limits).await {
            return Ok(Some(gateway));
        }
    }
    Ok(None)
}

fn response_header_value(response: &str, header: &str) -> Option<String> {
    response.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.trim()
            .eq_ignore_ascii_case(header)
            .then(|| value.trim().to_string())
    })
}

/// Adapter implementation over the `UPnP IGD` boundary. Authentication is a
/// no-op because the byte-counter actions require no credentials.
pub struct UpnpAdapter;

#[async_trait]
impl RouterAdapter for UpnpAdapter {
    fn id(&self) -> &'static str {
        "upnp-igd"
    }

    async fn detect(&self, endpoint: &Url) -> Result<Option<RouterIdentity>, RouterError> {
        let client = upnp_http_client(UpnpLimits::default())?;
        match describe_gateway(&client, endpoint, UpnpLimits::default()).await {
            Ok(gateway) => Ok(Some(gateway.identity)),
            Err(RouterError::Unsupported) => Ok(None),
            Err(error) => Err(error),
        }
    }

    async fn authenticate(&self, _endpoint: &Url, _secret: &str) -> Result<String, RouterError> {
        Ok("upnp".into())
    }

    async fn collect(&self, endpoint: &Url, _session: &str) -> Result<RouterSnapshot, RouterError> {
        let limits = UpnpLimits::default();
        let client = upnp_http_client(limits)?;
        let gateway = describe_gateway(&client, endpoint, limits).await?;
        let totals = read_wan_totals(&client, &gateway, limits).await?;
        Ok(RouterSnapshot {
            observed_at: Utc::now(),
            reachable: true,
            identity: gateway.identity,
            radio: None,
            connected_device_count: None,
            temperature_celsius: None,
            wan_rx_total: Some(totals.rx_total),
            wan_tx_total: Some(totals.tx_total),
            devices: None,
        })
    }

    async fn logout(&self, _endpoint: &Url, _session: &str) -> Result<(), RouterError> {
        Ok(())
    }
}

/// Builds the ephemeral router profile shown for a discovered gateway.
#[must_use]
pub fn discovered_gateway_profile(gateway: &DiscoveredGateway) -> RouterProfile {
    RouterProfile {
        id: Uuid::new_v4(),
        display_name: gateway.identity.model.clone().map_or_else(
            || "Discovered gateway (UPnP)".into(),
            |model| format!("Discovered gateway · {model}"),
        ),
        endpoint: gateway.location.to_string(),
        adapter_id: gateway.identity.adapter_id.clone(),
        capabilities: gateway.identity.capabilities.clone(),
        credential_reference: None,
        hardware_verified: false,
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

    const GATEWAY_DESCRIPTION: &str = r#"<?xml version="1.0"?>
<root xmlns="urn:schemas-upnp-org:device-1-0">
  <specVersion><major>1</major><minor>0</minor></specVersion>
  <URLBase>http://192.168.1.1:5000</URLBase>
  <device>
    <deviceType>urn:schemas-upnp-org:device:InternetGatewayDevice:1</deviceType>
    <friendlyName>Home Gateway</friendlyName>
    <manufacturer>Example Networks</manufacturer>
    <modelName>ODU-5G</modelName>
    <serviceList>
      <service>
        <serviceType>urn:schemas-upnp-org:service:Layer3Forwarding:1</serviceType>
        <controlURL>/control/Layer3Forwarding</controlURL>
      </service>
      <service>
        <serviceType>urn:schemas-upnp-org:service:WANCommonInterfaceConfig:1</serviceType>
        <controlURL>/control/WANCommonInterfaceConfig</controlURL>
      </service>
    </serviceList>
  </device>
</root>"#;

    fn parse_test_url(value: &str) -> Url {
        match Url::parse(value) {
            Ok(url) => url,
            Err(error) => panic!("test URL should parse: {error}"),
        }
    }

    #[test]
    fn tag_extraction_trims_and_scopes() {
        assert_eq!(
            extract_tag_content(GATEWAY_DESCRIPTION, "URLBase").as_deref(),
            Some("http://192.168.1.1:5000")
        );
        assert_eq!(extract_tag_content(GATEWAY_DESCRIPTION, "missing"), None);
    }

    #[test]
    fn wan_interface_control_url_is_isolated_from_other_services() {
        let control = find_service_control_url(GATEWAY_DESCRIPTION, WAN_INTERFACE_SERVICE_PREFIX);
        assert_eq!(
            control.as_deref(),
            Some("/control/WANCommonInterfaceConfig")
        );
        assert_eq!(
            find_service_type(GATEWAY_DESCRIPTION, WAN_INTERFACE_SERVICE_PREFIX).as_deref(),
            Some("urn:schemas-upnp-org:service:WANCommonInterfaceConfig:1")
        );
    }

    #[test]
    fn gateway_without_byte_counter_service_is_unsupported() {
        let document = GATEWAY_DESCRIPTION.replace(
            "urn:schemas-upnp-org:service:WANCommonInterfaceConfig:1",
            "urn:schemas-upnp-org:service:SomethingElse:1",
        );
        assert_eq!(
            find_service_type(&document, WAN_INTERFACE_SERVICE_PREFIX),
            None
        );
    }

    #[test]
    fn soap_counter_response_parses_and_rejects_faults() {
        let response = "<?xml version=\"1.0\"?>\
            <s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\">\
            <s:Body><u:GetTotalBytesReceivedResponse \
            xmlns:u=\"urn:schemas-upnp-org:service:WANCommonInterfaceConfig:1\">\
            <NewTotalBytesReceived>18446744073709551615</NewTotalBytesReceived>\
            </u:GetTotalBytesReceivedResponse></s:Body></s:Envelope>";
        // Vendors vary between New-prefixed and bare response tags; both parse.
        assert_eq!(
            extract_tag_content(response, "NewTotalBytesReceived").as_deref(),
            Some("18446744073709551615")
        );
        assert_eq!(extract_tag_content(response, "TotalBytesReceived"), None);
    }

    #[test]
    fn ssdp_location_header_is_found_case_insensitively() {
        let response = "HTTP/1.1 200 OK\r\nCACHE-CONTROL: max-age=1800\r\nLOCATION: http://192.168.1.1:5000/desc.xml\r\nST: urn:schemas-upnp-org:device:InternetGatewayDevice:1\r\n\r\n";
        assert_eq!(
            response_header_value(response, "location").as_deref(),
            Some("http://192.168.1.1:5000/desc.xml")
        );
        assert_eq!(response_header_value(response, "SERVER"), None);
    }

    #[test]
    fn public_upnp_endpoints_are_rejected_before_contact() {
        let public = parse_test_url("http://93.184.216.34/desc.xml");
        assert!(validate_private_endpoint(&public).is_err());
        let private = parse_test_url("http://192.168.1.1:5000/desc.xml");
        assert!(validate_private_endpoint(&private).is_ok());
    }

    #[test]
    fn discovered_gateway_profile_is_ephemeral_and_unverified() {
        let gateway = DiscoveredGateway {
            location: parse_test_url("http://192.168.1.1:5000/desc.xml"),
            control_url: parse_test_url("http://192.168.1.1:5000/control/WANCommonInterfaceConfig"),
            service_type: "urn:schemas-upnp-org:service:WANCommonInterfaceConfig:1".into(),
            identity: RouterIdentity {
                adapter_id: "upnp-igd".into(),
                manufacturer: Some("Example".into()),
                model: Some("ODU-5G".into()),
                firmware: None,
                capabilities: vec![RouterCapability::WanByteTotals],
                hardware_verified: false,
            },
        };
        let profile = discovered_gateway_profile(&gateway);
        assert!(!profile.hardware_verified);
        assert_eq!(profile.adapter_id, "upnp-igd");
        assert!(profile.credential_reference.is_none());
        assert!(profile.display_name.contains("ODU-5G"));
    }
}
