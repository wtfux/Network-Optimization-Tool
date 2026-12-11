//! `netopt-core` — Platform-independent domain model for the Windows Network Optimization Suite.
//!
//! Designed with strict separation between domain rules and OS side effects so that:
//! - UI clients (GPUI desktop app, future CLI, or Windows Service) share a single source of truth.
//! - Every optimization tweak is declaratively specified with current/target/default semantics.
//! - Execution can be simulated (Dry-Run), unit-tested via [`backend::MockBackend`], and audited.

pub mod adapter;
pub mod audit;
pub mod backend;
pub mod dns;
pub mod optimization;
pub mod profile;

pub use adapter::{AdapterSnapshot, AdapterType, BluetoothState, IpConfiguration, PhysicalAdapter};
pub use audit::{AuditEntry, AuditOperation, ExecutionReport, SystemSnapshot, TweakExecutionResult};
pub use backend::{BackendError, PrivilegeLevel, SystemBackend};
pub use dns::{DnsBenchSummary, DnsProbeResult, DnsProvider, LatencyTier, default_dns_providers};
pub use optimization::{
    OptimizationCategory, OptimizationPlan, OptimizationSummary, StaticIpPlan, TweakCompliance,
    TweakId, TweakSpec, TweakState, default_tweak_specs,
};
pub use profile::{OptimizationProfile, PresetKind, built_in_profiles};
