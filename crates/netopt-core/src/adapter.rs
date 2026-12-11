use serde::{Deserialize, Serialize};
use std::fmt;

/// Physical transport type of an active network adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AdapterType {
    Ethernet,
    WiFi,
    Unknown,
}

impl AdapterType {
    /// Classifies an adapter description using the same heuristics as the reference script.
    pub fn from_description(description: &str) -> Self {
        let lower = description.to_ascii_lowercase();
        if lower.contains("wi-fi")
            || lower.contains("wifi")
            || lower.contains("wireless")
            || lower.contains("wlan")
            || lower.contains("802.11")
        {
            Self::WiFi
        } else if !description.trim().is_empty() {
            Self::Ethernet
        } else {
            Self::Unknown
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Ethernet => "Ethernet",
            Self::WiFi => "Wi-Fi",
            Self::Unknown => "Unknown",
        }
    }
}

impl fmt::Display for AdapterType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// IPv4 addressing and DNS state detected on the active interface.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct IpConfiguration {
    pub ipv4_address: Option<String>,
    pub subnet_mask: String,
    pub gateway: Option<String>,
    pub is_static: bool,
    pub primary_dns: Option<String>,
    pub secondary_dns: Option<String>,
}

impl IpConfiguration {
    /// Derives the `.10` static IPv4 recommendation from the active DHCP/current IPv4 address
    /// (e.g. `192.168.1.42` -> `192.168.1.10`).
    pub fn recommended_static_ip(&self) -> Option<String> {
        let ip = self.ipv4_address.as_deref()?;
        let mut parts = ip.split('.');
        let a = parts.next()?;
        let b = parts.next()?;
        let c = parts.next()?;
        let _d = parts.next()?;
        if parts.next().is_some() {
            return None;
        }
        Some(format!("{a}.{b}.{c}.10"))
    }
}

/// Detected state of host Bluetooth hardware and service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BluetoothState {
    Enabled,
    Disabled,
    Missing,
}

impl BluetoothState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Enabled => "Enabled",
            Self::Disabled => "Disabled",
            Self::Missing => "Not Present",
        }
    }

    pub fn is_optimal(self) -> bool {
        matches!(self, Self::Disabled | Self::Missing)
    }
}

/// Active physical network adapter discovered on Windows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhysicalAdapter {
    /// Interface alias (e.g., `"Ethernet"` or `"Wi-Fi"`).
    pub interface_alias: String,
    /// Driver description (e.g., `"Intel(R) Ethernet Controller (3) I225-V"`).
    pub description: String,
    /// Interface GUID (`"{XXXXXXXX-...}"`).
    pub guid: String,
    /// Windows interface index (`ifIndex`) for DNS/IP operations.
    pub interface_index: Option<u32>,
    /// Friendly network profile / SSID name.
    pub network_name: String,
    /// Adapter medium (Ethernet / Wi-Fi).
    pub adapter_type: AdapterType,
    /// Registry instance key under `HKLM\...\Control\Class\{4d36e972-...}` (e.g., `"0001"`).
    pub registry_instance: Option<String>,
    /// Full HKLM registry path for the adapter's driver properties.
    pub registry_path: Option<String>,
    /// Current IPv4 and DNS state.
    pub ip: IpConfiguration,
}

/// Complete live telemetry snapshot of the host's active adapter and system state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdapterSnapshot {
    pub primary_adapter: Option<PhysicalAdapter>,
    pub all_up_guids: Vec<String>,
    pub bluetooth: BluetoothState,
    pub captured_at: chrono::DateTime<chrono::Utc>,
}

impl AdapterSnapshot {
    pub fn empty() -> Self {
        Self {
            primary_adapter: None,
            all_up_guids: Vec::new(),
            bluetooth: BluetoothState::Missing,
            captured_at: chrono::Utc::now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_recommended_static_ip() {
        let cfg = IpConfiguration {
            ipv4_address: Some("192.168.50.142".into()),
            subnet_mask: "255.255.255.0".into(),
            gateway: Some("192.168.50.1".into()),
            is_static: false,
            primary_dns: Some("192.168.50.1".into()),
            secondary_dns: None,
        };
        assert_eq!(cfg.recommended_static_ip().as_deref(), Some("192.168.50.10"));
    }

    #[test]
    fn classifies_adapter_types() {
        assert_eq!(
            AdapterType::from_description("Intel(R) Wi-Fi 6E AX211 160MHz"),
            AdapterType::WiFi
        );
        assert_eq!(
            AdapterType::from_description("Realtek Gaming 2.5GbE Family Controller"),
            AdapterType::Ethernet
        );
    }
}
