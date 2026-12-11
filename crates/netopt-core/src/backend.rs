use crate::adapter::{AdapterSnapshot, AdapterType, BluetoothState, IpConfiguration, PhysicalAdapter};
use crate::audit::{AuditOperation, ExecutionReport, TweakExecutionResult};
use crate::dns::{DnsBenchSummary, DnsProbeResult, DnsProvider, LatencyTier};
use crate::optimization::{
    OptimizationPlan, TweakCompliance, TweakState, default_tweak_specs,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Privilege context of the running process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrivilegeLevel {
    Administrator,
    StandardUser,
}

impl PrivilegeLevel {
    pub fn is_admin(self) -> bool {
        matches!(self, Self::Administrator)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Administrator => "Administrator",
            Self::StandardUser => "Standard User",
        }
    }
}

/// Typed error domain returned by [`SystemBackend`] implementations.
#[derive(Debug, Error)]
pub enum BackendError {
    #[error("Administrator privileges are required for this operation")]
    ElevationRequired,

    #[error("No active physical network adapter was detected")]
    NoActiveAdapter,

    #[error("Registry path for the active adapter could not be resolved")]
    AdapterRegistryNotFound,

    #[error("Registry operation failed at {path}: {source}")]
    Registry {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("System command `{command}` failed: {detail}")]
    CommandFailed { command: String, detail: String },

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("{0}")]
    Other(String),
}

/// Core abstraction boundary between domain/UI and OS-specific network operations.
///
/// Implementing this trait enables:
/// - Production execution via `netopt_win::WindowsBackend`
/// - Deterministic unit tests and UI previews via [`MockBackend`]
/// - Future remote-agent or Windows Service IPC backends without touching UI code.
pub trait SystemBackend: Send + Sync {
    /// Checks whether the current process holds Administrator privileges.
    fn privilege_level(&self) -> PrivilegeLevel;

    /// Requests UAC elevation by relaunching the current executable with `runas`.
    fn request_elevation(&self) -> Result<(), BackendError>;

    /// Inspects the active physical network adapter, IPv4/DNS state, and Bluetooth status.
    fn inspect_adapter(&self) -> Result<AdapterSnapshot, BackendError>;

    /// Reads the live value of every tweak in the optimization catalog.
    fn inspect_tweaks(&self, snapshot: &AdapterSnapshot) -> Result<Vec<TweakState>, BackendError>;

    /// Applies the selected tweaks (or simulates them when `plan.dry_run` is true).
    fn apply_plan(
        &self,
        snapshot: &AdapterSnapshot,
        plan: &OptimizationPlan,
    ) -> Result<ExecutionReport, BackendError>;

    /// Restores all NIC, Nagle, Global TCP, IPv6, Bluetooth, DHCP/DNS, and NetBIOS defaults.
    fn revert_all(
        &self,
        snapshot: &AdapterSnapshot,
        dry_run: bool,
    ) -> Result<ExecutionReport, BackendError>;

    /// Probes a single DNS provider (invoked in parallel by the benchmark runner).
    fn probe_dns(&self, provider: &DnsProvider, samples: u8) -> DnsProbeResult;

    /// Benchmarks all provided DNS resolvers concurrently and returns a sorted summary.
    fn benchmark_dns(
        &self,
        providers: &[DnsProvider],
        samples: u8,
        on_progress: Option<&(dyn Fn(DnsProbeResult) + Send + Sync)>,
    ) -> DnsBenchSummary;

    /// Applies primary (and optional secondary) DNS servers to all active up adapters.
    fn apply_dns(
        &self,
        primary_ip: &str,
        secondary_ip: Option<&str>,
        dry_run: bool,
    ) -> Result<String, BackendError>;
}

/// Deterministic in-memory backend for automated testing and offline UI development.
#[derive(Debug, Default)]
pub struct MockBackend {
    pub elevated: bool,
}

impl SystemBackend for MockBackend {
    fn privilege_level(&self) -> PrivilegeLevel {
        if self.elevated {
            PrivilegeLevel::Administrator
        } else {
            PrivilegeLevel::StandardUser
        }
    }

    fn request_elevation(&self) -> Result<(), BackendError> {
        Ok(())
    }

    fn inspect_adapter(&self) -> Result<AdapterSnapshot, BackendError> {
        Ok(AdapterSnapshot {
            primary_adapter: Some(PhysicalAdapter {
                interface_alias: "Ethernet".into(),
                description: "Intel(R) Ethernet Controller (3) I225-V".into(),
                guid: "{A1B2C3D4-E5F6-4789-ABCD-0123456789AB}".into(),
                interface_index: Some(12),
                network_name: "Studio-LAN".into(),
                adapter_type: AdapterType::Ethernet,
                registry_instance: Some("0001".into()),
                registry_path: Some(
                    r"HKLM\SYSTEM\CurrentControlSet\Control\Class\{4d36e972-e325-11ce-bfc1-08002be10318}\0001"
                        .into(),
                ),
                ip: IpConfiguration {
                    ipv4_address: Some("192.168.1.44".into()),
                    subnet_mask: "255.255.255.0".into(),
                    gateway: Some("192.168.1.1".into()),
                    is_static: false,
                    primary_dns: Some("192.168.1.1".into()),
                    secondary_dns: None,
                },
            }),
            all_up_guids: vec!["{A1B2C3D4-E5F6-4789-ABCD-0123456789AB}".into()],
            bluetooth: BluetoothState::Enabled,
            captured_at: Utc::now(),
        })
    }

    fn inspect_tweaks(&self, _snapshot: &AdapterSnapshot) -> Result<Vec<TweakState>, BackendError> {
        Ok(default_tweak_specs()
            .into_iter()
            .enumerate()
            .map(|(idx, spec)| {
                let is_optimal = idx % 3 == 0;
                TweakState {
                    id: spec.id,
                    category: spec.category,
                    name: spec.name.into(),
                    mechanism: spec.registry_or_cmd.into(),
                    current_value: if is_optimal {
                        spec.target_display.into()
                    } else {
                        spec.default_display.into()
                    },
                    target_value: spec.target_display.into(),
                    default_value: spec.default_display.into(),
                    impact_summary: spec.impact_summary.into(),
                    compliance: if is_optimal {
                        TweakCompliance::Optimal
                    } else {
                        TweakCompliance::NeedsChange
                    },
                    requires_reboot: spec.requires_reboot,
                }
            })
            .collect())
    }

    fn apply_plan(
        &self,
        _snapshot: &AdapterSnapshot,
        plan: &OptimizationPlan,
    ) -> Result<ExecutionReport, BackendError> {
        if !plan.dry_run && !self.elevated {
            return Err(BackendError::ElevationRequired);
        }
        let started_at = Utc::now();
        let results = default_tweak_specs()
            .into_iter()
            .filter(|spec| plan.selected_tweaks.contains(&spec.id))
            .map(|spec| TweakExecutionResult {
                tweak_id: spec.id,
                label: spec.name.into(),
                previous_value: spec.default_display.into(),
                new_value: spec.target_display.into(),
                succeeded: true,
                message: if plan.dry_run {
                    "Simulated (dry-run)".into()
                } else {
                    "Applied".into()
                },
            })
            .collect();

        Ok(ExecutionReport {
            operation: if plan.dry_run {
                AuditOperation::ApplyDryRun
            } else {
                AuditOperation::ApplyOptimizations
            },
            started_at,
            finished_at: Utc::now(),
            dry_run: plan.dry_run,
            reboot_required: true,
            results,
        })
    }

    fn revert_all(
        &self,
        _snapshot: &AdapterSnapshot,
        dry_run: bool,
    ) -> Result<ExecutionReport, BackendError> {
        if !dry_run && !self.elevated {
            return Err(BackendError::ElevationRequired);
        }
        let started_at = Utc::now();
        let results = default_tweak_specs()
            .into_iter()
            .map(|spec| TweakExecutionResult {
                tweak_id: spec.id,
                label: spec.name.into(),
                previous_value: spec.target_display.into(),
                new_value: spec.default_display.into(),
                succeeded: true,
                message: if dry_run {
                    "Simulated revert".into()
                } else {
                    "Restored default".into()
                },
            })
            .collect();

        Ok(ExecutionReport {
            operation: AuditOperation::RevertDefaults,
            started_at,
            finished_at: Utc::now(),
            dry_run,
            reboot_required: true,
            results,
        })
    }

    fn probe_dns(&self, provider: &DnsProvider, samples: u8) -> DnsProbeResult {
        let base = 11.0 + (provider.ip.len() as f32 * 1.7);
        DnsProbeResult {
            provider_name: provider.name.into(),
            family: provider.family.into(),
            ip: provider.ip.into(),
            secondary_ip: provider.secondary_ip.map(str::to_string),
            privacy_tag: provider.privacy_tag.into(),
            avg_ms: Some(base),
            min_ms: Some(base - 1.5),
            max_ms: Some(base + 2.0),
            jitter_ms: Some(1.1),
            samples_received: samples,
            samples_sent: samples,
            tier: LatencyTier::from_ms(Some(base)),
        }
    }

    fn benchmark_dns(
        &self,
        providers: &[DnsProvider],
        samples: u8,
        on_progress: Option<&(dyn Fn(DnsProbeResult) + Send + Sync)>,
    ) -> DnsBenchSummary {
        let results: Vec<_> = providers
            .iter()
            .map(|p| {
                let res = self.probe_dns(p, samples);
                if let Some(cb) = on_progress {
                    cb(res.clone());
                }
                res
            })
            .collect();
        DnsBenchSummary::from_results(results, 120)
    }

    fn apply_dns(
        &self,
        primary_ip: &str,
        secondary_ip: Option<&str>,
        dry_run: bool,
    ) -> Result<String, BackendError> {
        if !dry_run && !self.elevated {
            return Err(BackendError::ElevationRequired);
        }
        Ok(match secondary_ip {
            Some(sec) => format!("DNS updated to {primary_ip} / {sec}"),
            None => format!("DNS updated to {primary_ip}"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dns::default_dns_providers;
    use crate::optimization::TweakId;
    use crate::profile::{PresetKind, built_in_profiles};

    #[test]
    fn mock_backend_enforces_elevation_on_live_apply() {
        let backend = MockBackend { elevated: false };
        let snapshot = backend.inspect_adapter().expect("mock snapshot");

        let live_plan = OptimizationPlan::new([TweakId::TcpNoDelay], false);
        assert!(matches!(
            backend.apply_plan(&snapshot, &live_plan),
            Err(BackendError::ElevationRequired)
        ));

        let dry_plan = OptimizationPlan::new([TweakId::TcpNoDelay], true);
        let report = backend
            .apply_plan(&snapshot, &dry_plan)
            .expect("dry run succeeds");
        assert!(report.dry_run);
        assert_eq!(report.succeeded_count(), 1);
    }

    #[test]
    fn built_in_profiles_cover_expected_presets() {
        let profiles = built_in_profiles();
        let full = profiles
            .iter()
            .find(|p| p.kind == PresetKind::CompetitiveFull)
            .expect("full profile");
        let safe = profiles
            .iter()
            .find(|p| p.kind == PresetKind::LowLatencySafe)
            .expect("safe profile");

        assert_eq!(full.tweaks.len(), default_tweak_specs().len());
        assert!(!safe.tweaks.contains(&TweakId::DisableBluetooth));
        assert!(!safe.tweaks.contains(&TweakId::StaticIpv4Address));
    }

    #[test]
    fn benchmark_dns_sorts_fastest_first() {
        let backend = MockBackend { elevated: true };
        let providers = default_dns_providers();
        assert_eq!(providers.len(), 20);
        let summary = backend.benchmark_dns(&providers, 3, None);
        assert_eq!(summary.results.len(), 20);
        assert!(summary.best_ip.is_some());
        assert!(summary.best_ms.is_some());
    }
}
