use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt;

/// Logical grouping of optimizations displayed in the UI and profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum OptimizationCategory {
    AdapterOffload,
    PowerManagement,
    NagleAlgorithm,
    GlobalTcp,
    ProtocolPreference,
    Bluetooth,
    StaticIpAndNetBios,
}

impl OptimizationCategory {
    pub const ALL: &'static [Self] = &[
        Self::AdapterOffload,
        Self::PowerManagement,
        Self::NagleAlgorithm,
        Self::GlobalTcp,
        Self::ProtocolPreference,
        Self::Bluetooth,
        Self::StaticIpAndNetBios,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::AdapterOffload => "Adapter Buffers & Offload",
            Self::PowerManagement => "Power Management",
            Self::NagleAlgorithm => "Nagle's Algorithm",
            Self::GlobalTcp => "Global TCP Stack",
            Self::ProtocolPreference => "Protocol Preference",
            Self::Bluetooth => "Bluetooth Radio",
            Self::StaticIpAndNetBios => "Static IP & NetBIOS",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::AdapterOffload => "Adapter",
            Self::PowerManagement => "Power",
            Self::NagleAlgorithm => "Nagle",
            Self::GlobalTcp => "Global TCP",
            Self::ProtocolPreference => "IPv4/IPv6",
            Self::Bluetooth => "Bluetooth",
            Self::StaticIpAndNetBios => "Static IP",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::AdapterOffload => {
                "NIC driver LSO, checksum offload, interrupt moderation, jumbo frame, and ring buffer sizes."
            }
            Self::PowerManagement => {
                "Disables PCIe/NIC power saving, Energy-Efficient Ethernet (EEE), and Green Ethernet throttling."
            }
            Self::NagleAlgorithm => {
                "Eliminates TCP packet coalescing delays on active interfaces for deterministic low latency."
            }
            Self::GlobalTcp => {
                "Configures Windows TCP Chimney Offload, Receive-Side Scaling (RSS), and NetDMA."
            }
            Self::ProtocolPreference => {
                "Prioritizes IPv4 routing over IPv6 while retaining loopback and local IPv6 compatibility."
            }
            Self::Bluetooth => {
                "Disables Bluetooth PnP devices and stops the Bluetooth Support Service to cut RF/DPC overhead."
            }
            Self::StaticIpAndNetBios => {
                "Assigns a deterministic static IPv4 + Cloudflare DNS and disables legacy NetBIOS/LMHOSTS."
            }
        }
    }
}

impl fmt::Display for OptimizationCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Unique, stable identifier for every individual system tweak.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TweakId {
    // Adapter settings (HKLM\...\Control\Class\{4d36e972-...}\<inst>)
    LsoV2Ipv4,
    LsoV2Ipv6,
    LsoV1Ipv4,
    TcpChecksumOffloadIpv6,
    UdpChecksumOffloadIpv6,
    InterruptModeration,
    JumboPacket,
    ReceiveBuffers,
    TransmitBuffers,

    // Power Management
    PnpCapabilities,
    EnergyEfficientEthernet,
    AdvancedEee,
    GreenEthernet,
    GigaLite,
    UlpMode,
    SipsEnabled,

    // Nagle's Algorithm (per active interface GUID)
    TcpAckFrequency,
    TcpNoDelay,
    TcpDelAckTicks,

    // Global TCP
    TcpChimneyOffload,
    ReceiveSideScaling,
    NetDma,

    // Protocol Preference
    PreferIpv4OverIpv6,

    // Bluetooth
    DisableBluetooth,

    // Static IP & NetBIOS
    StaticIpv4Address,
    DisableNetBios,
    DisableLmHosts,
}

/// Compliance state comparing live OS telemetry against the optimization target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TweakCompliance {
    /// Current system value already matches the optimization target.
    Optimal,
    /// Current value differs from the target and will be modified if applied.
    NeedsChange,
    /// Setting could not be read or does not apply to current hardware (e.g., no Bluetooth).
    NotApplicable,
}

impl TweakCompliance {
    pub fn label(self) -> &'static str {
        match self {
            Self::Optimal => "Optimal",
            Self::NeedsChange => "Pending",
            Self::NotApplicable => "N/A",
        }
    }
}

/// Static declarative specification of an optimization tweak.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TweakSpec {
    pub id: TweakId,
    pub category: OptimizationCategory,
    pub name: &'static str,
    pub registry_or_cmd: &'static str,
    pub target_display: &'static str,
    pub default_display: &'static str,
    pub impact_summary: &'static str,
    pub requires_reboot: bool,
    pub requires_admin: bool,
    /// Whether this tweak is enabled by default in the Gaming Low-Latency profile.
    pub default_selected: bool,
}

/// Runtime inspected state of a single tweak, pairing its spec with live OS values.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TweakState {
    pub id: TweakId,
    pub category: OptimizationCategory,
    pub name: String,
    pub mechanism: String,
    pub current_value: String,
    pub target_value: String,
    pub default_value: String,
    pub impact_summary: String,
    pub compliance: TweakCompliance,
    pub requires_reboot: bool,
}

/// Explicit configuration for the Static IP optimization step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StaticIpPlan {
    pub ipv4_address: String,
    pub subnet_mask: String,
    pub gateway: String,
    pub primary_dns: String,
    pub secondary_dns: String,
}

impl Default for StaticIpPlan {
    fn default() -> Self {
        Self {
            ipv4_address: String::new(),
            subnet_mask: "255.255.255.0".into(),
            gateway: String::new(),
            primary_dns: "1.1.1.1".into(),
            secondary_dns: "1.0.0.1".into(),
        }
    }
}

/// Execution plan passed to [`crate::backend::SystemBackend::apply_plan`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OptimizationPlan {
    pub selected_tweaks: BTreeSet<TweakId>,
    pub static_ip: Option<StaticIpPlan>,
    pub dry_run: bool,
}

impl OptimizationPlan {
    pub fn new(selected: impl IntoIterator<Item = TweakId>, dry_run: bool) -> Self {
        Self {
            selected_tweaks: selected.into_iter().collect(),
            static_ip: None,
            dry_run,
        }
    }
}

/// Aggregated compliance metrics computed from all inspected [`TweakState`] entries.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OptimizationSummary {
    pub total: usize,
    pub optimal: usize,
    pub needs_change: usize,
    pub not_applicable: usize,
}

impl OptimizationSummary {
    pub fn from_states(states: &[TweakState]) -> Self {
        let mut summary = Self::default();
        for state in states {
            summary.total += 1;
            match state.compliance {
                TweakCompliance::Optimal => summary.optimal += 1,
                TweakCompliance::NeedsChange => summary.needs_change += 1,
                TweakCompliance::NotApplicable => summary.not_applicable += 1,
            }
        }
        summary
    }

    /// Returns a 0..=100 compliance score (excluding non-applicable hardware items).
    pub fn health_score(self) -> u8 {
        let applicable = self.optimal + self.needs_change;
        if applicable == 0 {
            return 100;
        }
        ((self.optimal as f32 / applicable as f32) * 100.0).round() as u8
    }
}

/// Returns the complete canonical catalog of all 27 optimizations derived from
/// `Network Optimization Tool.bat`.
pub fn default_tweak_specs() -> Vec<TweakSpec> {
    use OptimizationCategory::*;
    use TweakId::*;

    vec![
        // ── Adapter Buffers & Offload ────────────────────────────────────────
        TweakSpec {
            id: LsoV2Ipv4,
            category: AdapterOffload,
            name: "Large Send Offload v2 (IPv4)",
            registry_or_cmd: r"NIC Class\*LsoV2IPv4 (REG_SZ)",
            target_display: "0 (Disabled)",
            default_display: "1 (Enabled)",
            impact_summary: "Prevents NIC TCP segmentation batching that can cause micro-spikes.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        TweakSpec {
            id: LsoV2Ipv6,
            category: AdapterOffload,
            name: "Large Send Offload v2 (IPv6)",
            registry_or_cmd: r"NIC Class\*LsoV2IPv6 (REG_SZ)",
            target_display: "0 (Disabled)",
            default_display: "1 (Enabled)",
            impact_summary: "Disables IPv6 hardware segmentation coalescing on the NIC.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        TweakSpec {
            id: LsoV1Ipv4,
            category: AdapterOffload,
            name: "Large Send Offload v1 (IPv4)",
            registry_or_cmd: r"NIC Class\*LsoV1IPv4 (REG_SZ)",
            target_display: "0 (Disabled)",
            default_display: "1 (Enabled)",
            impact_summary: "Disables legacy LSO v1 batching for immediate packet dispatch.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        TweakSpec {
            id: TcpChecksumOffloadIpv6,
            category: AdapterOffload,
            name: "TCP Checksum Offload (IPv6)",
            registry_or_cmd: r"NIC Class\*TCPChecksumOffloadIPv6 (REG_SZ)",
            target_display: "3 (Rx & Tx)",
            default_display: "3 (Rx & Tx)",
            impact_summary: "Offloads IPv6 TCP checksum calculation to NIC hardware.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        TweakSpec {
            id: UdpChecksumOffloadIpv6,
            category: AdapterOffload,
            name: "UDP Checksum Offload (IPv6)",
            registry_or_cmd: r"NIC Class\*UDPChecksumOffloadIPv6 (REG_SZ)",
            target_display: "3 (Rx & Tx)",
            default_display: "3 (Rx & Tx)",
            impact_summary: "Offloads IPv6 UDP checksum calculation to NIC hardware.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        TweakSpec {
            id: InterruptModeration,
            category: AdapterOffload,
            name: "Interrupt Moderation",
            registry_or_cmd: r"NIC Class\*InterruptModeration (REG_SZ)",
            target_display: "1 (Enabled)",
            default_display: "1 (Enabled)",
            impact_summary: "Balances DPC interrupt load under sustained packet rates.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        TweakSpec {
            id: JumboPacket,
            category: AdapterOffload,
            name: "Jumbo Packet MTU",
            registry_or_cmd: r"NIC Class\*JumboPacket (REG_SZ)",
            target_display: "1510",
            default_display: "1514",
            impact_summary: "Constrains Ethernet frame size to 1510 bytes to prevent fragmentation.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        TweakSpec {
            id: ReceiveBuffers,
            category: AdapterOffload,
            name: "Receive Buffers",
            registry_or_cmd: r"NIC Class\*ReceiveBuffers (REG_SZ)",
            target_display: "512",
            default_display: "256",
            impact_summary: "Expands NIC receive descriptor ring to avoid burst packet drops.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        TweakSpec {
            id: TransmitBuffers,
            category: AdapterOffload,
            name: "Transmit Buffers",
            registry_or_cmd: r"NIC Class\*TransmitBuffers (REG_SZ)",
            target_display: "128",
            default_display: "256",
            impact_summary: "Keeps transmit queue shallow to minimize bufferbloat latency.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        // ── Power Management ─────────────────────────────────────────────────
        TweakSpec {
            id: PnpCapabilities,
            category: PowerManagement,
            name: "NIC Power Saving (PnPCapabilities)",
            registry_or_cmd: r"NIC Class\PnPCapabilities (REG_DWORD)",
            target_display: "24 (0x18)",
            default_display: "0",
            impact_summary: "Prevents Windows from powering down the NIC to save power.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        TweakSpec {
            id: EnergyEfficientEthernet,
            category: PowerManagement,
            name: "Energy-Efficient Ethernet (EEE)",
            registry_or_cmd: r"NIC Class\*EEE (REG_SZ)",
            target_display: "0 (Disabled)",
            default_display: "1 (Enabled)",
            impact_summary: "Stops IEEE 802.3az link-sleep transitions that add wake latency.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        TweakSpec {
            id: AdvancedEee,
            category: PowerManagement,
            name: "Advanced EEE",
            registry_or_cmd: r"NIC Class\AdvancedEEE (REG_SZ)",
            target_display: "0 (Disabled)",
            default_display: "1 (Enabled)",
            impact_summary: "Disables vendor-extended low-power idle states on the PHY.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        TweakSpec {
            id: GreenEthernet,
            category: PowerManagement,
            name: "Green Ethernet",
            registry_or_cmd: r"NIC Class\EnableGreenEthernet (REG_SZ)",
            target_display: "0 (Disabled)",
            default_display: "1 (Enabled)",
            impact_summary: "Prevents automatic cable-length power scaling and link throttling.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        TweakSpec {
            id: GigaLite,
            category: PowerManagement,
            name: "Gigabit Lite",
            registry_or_cmd: r"NIC Class\GigaLite (REG_SZ)",
            target_display: "0 (Disabled)",
            default_display: "Default",
            impact_summary: "Ensures full gigabit negotiation without power-saving downshifts.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        TweakSpec {
            id: UlpMode,
            category: PowerManagement,
            name: "Ultra Low Power Mode (ULP)",
            registry_or_cmd: r"NIC Class\ULPMode (REG_SZ)",
            target_display: "0 (Disabled)",
            default_display: "Default",
            impact_summary: "Disables Intel/Realtek ultra-low-power link standby.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        TweakSpec {
            id: SipsEnabled,
            category: PowerManagement,
            name: "System Idle Power Saver (SIPS)",
            registry_or_cmd: r"NIC Class\SipsEnabled (REG_SZ)",
            target_display: "0 (Disabled)",
            default_display: "Default",
            impact_summary: "Keeps NIC clocks active when CPU utilization drops.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        // ── Nagle's Algorithm ────────────────────────────────────────────────
        TweakSpec {
            id: TcpAckFrequency,
            category: NagleAlgorithm,
            name: "TCP ACK Frequency",
            registry_or_cmd: r"Tcpip\Parameters\Interfaces\<GUID>\TcpAckFrequency",
            target_display: "1 (Immediate)",
            default_display: "Removed (2)",
            impact_summary: "Sends a TCP ACK for every segment without waiting for a second packet.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        TweakSpec {
            id: TcpNoDelay,
            category: NagleAlgorithm,
            name: "TCP NoDelay",
            registry_or_cmd: r"Tcpip\Parameters\Interfaces\<GUID>\TCPNoDelay",
            target_display: "1 (Enabled)",
            default_display: "Removed",
            impact_summary: "Disables Nagle packet coalescing on all active network interfaces.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        TweakSpec {
            id: TcpDelAckTicks,
            category: NagleAlgorithm,
            name: "TCP Delayed ACK Ticks",
            registry_or_cmd: r"Tcpip\Parameters\Interfaces\<GUID>\TcpDelAckTicks",
            target_display: "0 (None)",
            default_display: "Removed (2)",
            impact_summary: "Sets the delayed ACK timer to zero ticks for immediate responses.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        // ── Global TCP Stack ─────────────────────────────────────────────────
        TweakSpec {
            id: TcpChimneyOffload,
            category: GlobalTcp,
            name: "TCP Chimney Offload",
            registry_or_cmd: "netsh int tcp set global chimney=disabled",
            target_display: "disabled",
            default_display: "default",
            impact_summary: "Keeps TCP state processing on modern multi-core CPUs instead of NIC firmware.",
            requires_reboot: false,
            requires_admin: true,
            default_selected: true,
        },
        TweakSpec {
            id: ReceiveSideScaling,
            category: GlobalTcp,
            name: "Receive-Side Scaling (RSS)",
            registry_or_cmd: "netsh int tcp set global rss=enabled",
            target_display: "enabled",
            default_display: "default",
            impact_summary: "Distributes incoming network packet processing across multiple CPU cores.",
            requires_reboot: false,
            requires_admin: true,
            default_selected: true,
        },
        TweakSpec {
            id: NetDma,
            category: GlobalTcp,
            name: "NetDMA (EnableTCPA)",
            registry_or_cmd: r"Tcpip\Parameters\EnableTCPA (REG_DWORD)",
            target_display: "0 (Disabled)",
            default_display: "Removed",
            impact_summary: "Disables deprecated NetDMA offload path for predictable latency.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        // ── Protocol Preference ──────────────────────────────────────────────
        TweakSpec {
            id: PreferIpv4OverIpv6,
            category: ProtocolPreference,
            name: "Prefer IPv4 over IPv6",
            registry_or_cmd: r"Tcpip6\Parameters\DisabledComponents (REG_DWORD)",
            target_display: "0x20 (32)",
            default_display: "Removed (0)",
            impact_summary: "Sets Windows prefix policy to prefer IPv4 routes over IPv6.",
            requires_reboot: true,
            requires_admin: true,
            default_selected: true,
        },
        // ── Bluetooth Radio ──────────────────────────────────────────────────
        TweakSpec {
            id: DisableBluetooth,
            category: Bluetooth,
            name: "Disable Bluetooth Radio & Service",
            registry_or_cmd: "PnP Bluetooth + sc config bthserv start=disabled",
            target_display: "Disabled",
            default_display: "Enabled (Demand)",
            impact_summary: "Eliminates 2.4 GHz RF interference and Bluetooth stack DPC polling.",
            requires_reboot: false,
            requires_admin: true,
            default_selected: false, // Safer opt-in for desktops using BT peripherals
        },
        // ── Static IP & NetBIOS ──────────────────────────────────────────────
        TweakSpec {
            id: StaticIpv4Address,
            category: StaticIpAndNetBios,
            name: "Static IPv4 & Cloudflare DNS",
            registry_or_cmd: "netsh interface ip set address/dns + ipconfig /flushdns",
            target_display: "<subnet>.10 + 1.1.1.1 / 1.0.0.1",
            default_display: "DHCP Automatic",
            impact_summary: "Pins a static local IPv4 address with 1.1.1.1 / 1.0.0.1 DNS servers.",
            requires_reboot: false,
            requires_admin: true,
            default_selected: false, // Opt-in so users review IP before applying
        },
        TweakSpec {
            id: DisableNetBios,
            category: StaticIpAndNetBios,
            name: "Disable NetBIOS over TCP/IP",
            registry_or_cmd: r"NetBT\Parameters\Interfaces\Tcpip_<GUID>\NetbiosOptions",
            target_display: "2 (Disabled)",
            default_display: "Removed (0)",
            impact_summary: "Stops legacy broadcast NetBIOS name resolution chatter on LAN.",
            requires_reboot: false,
            requires_admin: true,
            default_selected: true,
        },
        TweakSpec {
            id: DisableLmHosts,
            category: StaticIpAndNetBios,
            name: "Disable LMHOSTS Lookup",
            registry_or_cmd: r"NetBT\Parameters\EnableLMHOSTS (REG_DWORD)",
            target_display: "0 (Disabled)",
            default_display: "Removed (1)",
            impact_summary: "Disables legacy LMHOSTS file lookups during name resolution.",
            requires_reboot: false,
            requires_admin: true,
            default_selected: true,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_score_excludes_not_applicable() {
        let states = vec![
            TweakState {
                id: TweakId::LsoV2Ipv4,
                category: OptimizationCategory::AdapterOffload,
                name: "LSO".into(),
                mechanism: "reg".into(),
                current_value: "0".into(),
                target_value: "0".into(),
                default_value: "1".into(),
                impact_summary: String::new(),
                compliance: TweakCompliance::Optimal,
                requires_reboot: true,
            },
            TweakState {
                id: TweakId::TcpNoDelay,
                category: OptimizationCategory::NagleAlgorithm,
                name: "Nagle".into(),
                mechanism: "reg".into(),
                current_value: "?".into(),
                target_value: "1".into(),
                default_value: "Removed".into(),
                impact_summary: String::new(),
                compliance: TweakCompliance::NeedsChange,
                requires_reboot: true,
            },
            TweakState {
                id: TweakId::DisableBluetooth,
                category: OptimizationCategory::Bluetooth,
                name: "BT".into(),
                mechanism: "pnp".into(),
                current_value: "Missing".into(),
                target_value: "Disabled".into(),
                default_value: "Enabled".into(),
                impact_summary: String::new(),
                compliance: TweakCompliance::NotApplicable,
                requires_reboot: false,
            },
        ];

        let summary = OptimizationSummary::from_states(&states);
        assert_eq!(summary.total, 3);
        assert_eq!(summary.optimal, 1);
        assert_eq!(summary.needs_change, 1);
        assert_eq!(summary.not_applicable, 1);
        assert_eq!(summary.health_score(), 50);
    }
}
