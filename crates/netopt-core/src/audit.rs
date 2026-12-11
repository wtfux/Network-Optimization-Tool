use crate::adapter::AdapterSnapshot;
use crate::optimization::{TweakId, TweakState};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Category of audited operation executed by the suite.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuditOperation {
    Inspect,
    ApplyOptimizations,
    ApplyDryRun,
    RevertDefaults,
    ApplyDns,
    ExportSnapshot,
}

impl AuditOperation {
    pub fn label(self) -> &'static str {
        match self {
            Self::Inspect => "Telemetry Scan",
            Self::ApplyOptimizations => "Apply Optimizations",
            Self::ApplyDryRun => "Dry-Run Simulation",
            Self::RevertDefaults => "Revert to Defaults",
            Self::ApplyDns => "Apply DNS Resolver",
            Self::ExportSnapshot => "Export Snapshot",
        }
    }
}

/// Outcome of applying or reverting a single tweak.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TweakExecutionResult {
    pub tweak_id: TweakId,
    pub label: String,
    pub previous_value: String,
    pub new_value: String,
    pub succeeded: bool,
    pub message: String,
}

/// Aggregated report returned after an apply or revert transaction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionReport {
    pub operation: AuditOperation,
    pub started_at: DateTime<Utc>,
    pub finished_at: DateTime<Utc>,
    pub dry_run: bool,
    pub reboot_required: bool,
    pub results: Vec<TweakExecutionResult>,
}

impl ExecutionReport {
    pub fn succeeded_count(&self) -> usize {
        self.results.iter().filter(|r| r.succeeded).count()
    }

    pub fn failed_count(&self) -> usize {
        self.results.iter().filter(|r| !r.succeeded).count()
    }
}

/// Structured audit event stored in the session ledger and exportable as JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditEntry {
    pub timestamp: DateTime<Utc>,
    pub operation: AuditOperation,
    pub summary: String,
    pub succeeded: bool,
    pub details: Vec<String>,
}

/// Point-in-time exportable snapshot of adapter telemetry + every tweak's live value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemSnapshot {
    pub schema_version: u32,
    pub captured_at: DateTime<Utc>,
    pub hostname: String,
    pub adapter: AdapterSnapshot,
    pub tweaks: Vec<TweakState>,
}

impl SystemSnapshot {
    pub const CURRENT_SCHEMA_VERSION: u32 = 1;

    pub fn to_pretty_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}
