//! `netopt-win` — Native Windows implementation of [`netopt_core::SystemBackend`].
//!
//! Uses direct Win32 APIs (`OpenProcessToken`, `ShellExecuteW`, `IcmpSendEcho`),
//! native Windows Registry I/O (`winreg`), and hidden (`CREATE_NO_WINDOW`) system
//! commands to deliver sub-second inspection, parallel DNS benchmarking, and safe
//! apply/revert transactions.

mod adapter;
mod command;
mod dns;
mod privilege;
mod registry;
mod tweaks;

use netopt_core::{
    AdapterSnapshot, BackendError, DnsBenchSummary, DnsProbeResult, DnsProvider, ExecutionReport,
    OptimizationPlan, PrivilegeLevel, SystemBackend, TweakState,
};

/// Production Windows backend implementing [`SystemBackend`].
#[derive(Debug, Default, Clone)]
pub struct WindowsBackend;

impl WindowsBackend {
    pub fn new() -> Self {
        Self
    }
}

impl SystemBackend for WindowsBackend {
    fn privilege_level(&self) -> PrivilegeLevel {
        privilege::current_privilege_level()
    }

    fn request_elevation(&self) -> Result<(), BackendError> {
        privilege::relaunch_elevated()
    }

    fn inspect_adapter(&self) -> Result<AdapterSnapshot, BackendError> {
        adapter::inspect_active_adapter()
    }

    fn inspect_tweaks(&self, snapshot: &AdapterSnapshot) -> Result<Vec<TweakState>, BackendError> {
        tweaks::inspect_all_tweaks(snapshot)
    }

    fn apply_plan(
        &self,
        snapshot: &AdapterSnapshot,
        plan: &OptimizationPlan,
    ) -> Result<ExecutionReport, BackendError> {
        if !plan.dry_run && !self.privilege_level().is_admin() {
            return Err(BackendError::ElevationRequired);
        }
        tweaks::apply_optimization_plan(snapshot, plan)
    }

    fn revert_all(
        &self,
        snapshot: &AdapterSnapshot,
        dry_run: bool,
    ) -> Result<ExecutionReport, BackendError> {
        if !dry_run && !self.privilege_level().is_admin() {
            return Err(BackendError::ElevationRequired);
        }
        tweaks::revert_all_optimizations(snapshot, dry_run)
    }

    fn probe_dns(&self, provider: &DnsProvider, samples: u8) -> DnsProbeResult {
        dns::probe_single_provider(provider, samples)
    }

    fn benchmark_dns(
        &self,
        providers: &[DnsProvider],
        samples: u8,
        on_progress: Option<&(dyn Fn(DnsProbeResult) + Send + Sync)>,
    ) -> DnsBenchSummary {
        dns::benchmark_all_providers(providers, samples, on_progress)
    }

    fn apply_dns(
        &self,
        primary_ip: &str,
        secondary_ip: Option<&str>,
        dry_run: bool,
    ) -> Result<String, BackendError> {
        if !dry_run && !self.privilege_level().is_admin() {
            return Err(BackendError::ElevationRequired);
        }
        dns::apply_dns_to_active_adapters(primary_ip, secondary_ip, dry_run)
    }
}
