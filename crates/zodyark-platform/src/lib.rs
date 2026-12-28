//! Isolated native integrations that do not belong in the portable domain core.

use keyring::Entry;
use thiserror::Error;

const SERVICE: &str = "xyz.temidayo.zodyark";

#[derive(Debug, Error)]
pub enum SecretError {
    #[error("native credential store failed: {0}")]
    Store(String),
}

pub struct NativeSecretStore;

impl NativeSecretStore {
    pub fn set(reference: &str, secret: &str) -> Result<(), SecretError> {
        Entry::new(SERVICE, reference)
            .map_err(|error| SecretError::Store(error.to_string()))?
            .set_password(secret)
            .map_err(|error| SecretError::Store(error.to_string()))
    }

    pub fn get(reference: &str) -> Result<Option<String>, SecretError> {
        let entry = Entry::new(SERVICE, reference)
            .map_err(|error| SecretError::Store(error.to_string()))?;
        match entry.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(SecretError::Store(error.to_string())),
        }
    }

    pub fn delete(reference: &str) -> Result<(), SecretError> {
        let entry = Entry::new(SERVICE, reference)
            .map_err(|error| SecretError::Store(error.to_string()))?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(SecretError::Store(error.to_string())),
        }
    }
}

/// Redacts secrets and common credential-bearing fields before logging or export.
#[must_use]
pub fn redact_sensitive(input: &str) -> String {
    let mut output = input.to_string();
    for marker in [
        "authorization",
        "api_key",
        "api-key",
        "password",
        "cookie",
        "set-cookie",
        "router_session",
    ] {
        output = redact_after_marker(&output, marker);
    }
    output
}

fn redact_after_marker(input: &str, marker: &str) -> String {
    let lower = input.to_ascii_lowercase();
    let mut output = input.to_string();
    let mut offset = 0;
    while let Some(relative) = lower[offset..].find(marker) {
        let start = offset + relative + marker.len();
        let tail = &input[start..];
        let separator = tail
            .find([':', '='])
            .map_or(start, |index| start + index + 1);
        let end = input[separator..]
            .find([',', '&', '\n', '\r', '"'])
            .map_or(input.len(), |index| separator + index);
        if separator < end {
            output.replace_range(separator..end, "[REDACTED]");
        }
        offset = end.max(start + 1);
        if offset >= lower.len() {
            break;
        }
    }
    output
}

/// Cumulative byte counters for one network interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterfaceCounters {
    /// Operating-system interface name, such as `Ethernet` or `Wi-Fi`.
    pub name: String,
    pub rx_total: u64,
    pub tx_total: u64,
}

/// Reads cumulative network-interface byte counters from the operating system.
/// Counters are monotonic since boot; callers compute deltas themselves.
pub trait InterfaceCounterReader: Send + Sync {
    fn read_counters(&self) -> Vec<InterfaceCounters>;
}

/// Cross-platform reader backed by `sysinfo`. Loopback interfaces are excluded;
/// virtual adapters (Hyper-V, WSL, VPN tunnels) stay visible so their traffic
/// is never silently merged or hidden.
pub struct SysinfoCounterReader;

impl SysinfoCounterReader {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl Default for SysinfoCounterReader {
    fn default() -> Self {
        Self::new()
    }
}

fn is_loopback(name: &str) -> bool {
    matches!(name, "lo" | "lo0") || name.to_ascii_lowercase().contains("loopback")
}

impl InterfaceCounterReader for SysinfoCounterReader {
    fn read_counters(&self) -> Vec<InterfaceCounters> {
        let networks = sysinfo::Networks::new_with_refreshed_list();
        networks
            .iter()
            .filter(|(name, _)| !is_loopback(name))
            .map(|(name, data)| InterfaceCounters {
                name: name.clone(),
                rx_total: data.total_received(),
                tx_total: data.total_transmitted(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_secrets_are_removed() {
        let source = "authorization: Bearer abc123\npassword=hunter2&safe=yes";
        let sanitized = redact_sensitive(source);
        assert!(!sanitized.contains("abc123"));
        assert!(!sanitized.contains("hunter2"));
        assert!(sanitized.contains("safe=yes"));
    }

    #[test]
    fn interface_counters_are_readable_and_loopback_free() {
        let counters = SysinfoCounterReader::new().read_counters();
        assert!(counters.iter().all(|counter| !is_loopback(&counter.name)));
        for name in ["lo", "lo0", "Loopback Pseudo-Interface 1"] {
            assert!(is_loopback(name));
        }
        assert!(!is_loopback("en0"));
    }
}
