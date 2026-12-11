use crate::optimization::{TweakId, default_tweak_specs};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Built-in enterprise optimization profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PresetKind {
    /// Complete script parity: NIC buffers, LSO off, power savings off, Nagle off, RSS on, IPv4 pref, Bluetooth off, Static IP.
    CompetitiveFull,
    /// Safe low-latency profile: all NIC, power, Nagle, TCP & NetBIOS tweaks without disabling Bluetooth or forcing static IP.
    LowLatencySafe,
    /// Minimal non-invasive profile: Nagle + Global TCP + NetBIOS only.
    BalancedWorkstation,
    /// User-customized tweak selection.
    Custom,
}

impl PresetKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::CompetitiveFull => "Competitive Full",
            Self::LowLatencySafe => "Low-Latency Safe",
            Self::BalancedWorkstation => "Balanced Workstation",
            Self::Custom => "Custom Selection",
        }
    }
}

/// A named, serializable set of network optimization tweaks for repeatable fleet/host deployment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OptimizationProfile {
    pub kind: PresetKind,
    pub name: String,
    pub description: String,
    pub tweaks: BTreeSet<TweakId>,
}

/// Returns the built-in presets ready for 1-click selection in the UI.
pub fn built_in_profiles() -> Vec<OptimizationProfile> {
    let all_ids: BTreeSet<TweakId> = default_tweak_specs().into_iter().map(|s| s.id).collect();
    let safe_ids: BTreeSet<TweakId> = default_tweak_specs()
        .into_iter()
        .filter(|s| s.default_selected)
        .map(|s| s.id)
        .collect();
    let balanced_ids: BTreeSet<TweakId> = [
        TweakId::TcpAckFrequency,
        TweakId::TcpNoDelay,
        TweakId::TcpDelAckTicks,
        TweakId::TcpChimneyOffload,
        TweakId::ReceiveSideScaling,
        TweakId::NetDma,
        TweakId::DisableNetBios,
        TweakId::DisableLmHosts,
    ]
    .into_iter()
    .collect();

    vec![
        OptimizationProfile {
            kind: PresetKind::LowLatencySafe,
            name: "Low-Latency Safe".into(),
            description: "Applies NIC offloads, power management, Nagle, Global TCP, IPv4 preference, and NetBIOS while leaving Bluetooth & DHCP untouched.".into(),
            tweaks: safe_ids,
        },
        OptimizationProfile {
            kind: PresetKind::CompetitiveFull,
            name: "Competitive Full (Script Parity)".into(),
            description: "Applies every optimization from Network Optimization Tool.bat including disabling Bluetooth and pinning a static IPv4 + Cloudflare DNS.".into(),
            tweaks: all_ids,
        },
        OptimizationProfile {
            kind: PresetKind::BalancedWorkstation,
            name: "Balanced Workstation".into(),
            description: "Non-invasive TCP stack & Nagle tuning without altering NIC driver buffers or hardware power states.".into(),
            tweaks: balanced_ids,
        },
    ]
}
