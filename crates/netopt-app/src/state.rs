use chrono::Utc;
use futures::StreamExt;
use gpui::{Context, EventEmitter, Window};
use netopt_core::{
    AdapterSnapshot, AuditEntry, AuditOperation, DnsBenchSummary, DnsProbeResult, ExecutionReport,
    OptimizationCategory, OptimizationPlan, OptimizationSummary, PresetKind, PrivilegeLevel,
    SystemBackend, SystemSnapshot, TweakCompliance, TweakId, TweakState, built_in_profiles,
    default_dns_providers,
};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

/// Primary navigation routes in the application shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Dashboard,
    Optimizations,
    DnsBench,
    Audit,
    Settings,
}

impl Route {
    pub const ALL: &'static [Self] = &[
        Self::Dashboard,
        Self::Optimizations,
        Self::DnsBench,
        Self::Audit,
        Self::Settings,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Dashboard => "Overview",
            Self::Optimizations => "Optimizations",
            Self::DnsBench => "DNS Benchmark",
            Self::Audit => "Snapshots & Revert",
            Self::Settings => "Preferences",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Dashboard => "icons/dashboard.svg",
            Self::Optimizations => "icons/sliders.svg",
            Self::DnsBench => "icons/globe.svg",
            Self::Audit => "icons/history.svg",
            Self::Settings => "icons/settings.svg",
        }
    }

    pub fn shortcut(self) -> &'static str {
        match self {
            Self::Dashboard => "Ctrl+1",
            Self::Optimizations => "Ctrl+2",
            Self::DnsBench => "Ctrl+3",
            Self::Audit => "Ctrl+4",
            Self::Settings => "Ctrl+5",
        }
    }
}

/// Active confirmation or report modal overlay.
#[derive(Debug, Clone)]
pub enum ActiveModal {
    ConfirmApply,
    ConfirmRevert,
    ExecutionReport(ExecutionReport),
}

/// Severity tone for transient toast notifications.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub struct ToastMessage {
    pub id: u64,
    pub kind: ToastKind,
    pub title: String,
    pub detail: Option<String>,
}

/// Domain events emitted by [`AppStore`] for loosely coupled subscribers/extensions.
#[derive(Debug, Clone)]
pub enum StoreEvent {
    TelemetryUpdated,
    BenchmarkFinished,
}

/// Central GPUI `Entity<AppStore>` managing all asynchronous telemetry, tweak selection,
/// parallel DNS benchmarking, audit ledger, modals, and toast notifications.
pub struct AppStore {
    pub backend: Arc<dyn SystemBackend>,
    pub route: Route,
    pub privilege: PrivilegeLevel,
    pub dry_run: bool,

    // Live system state
    pub adapter: AdapterSnapshot,
    pub tweaks: Vec<TweakState>,
    pub summary: OptimizationSummary,
    pub is_scanning: bool,
    pub is_applying: bool,
    pub reboot_required: bool,

    // Selection & filtering on the Optimizations page
    pub active_preset: PresetKind,
    pub selected_tweaks: BTreeSet<TweakId>,
    pub category_filter: Option<OptimizationCategory>,
    pub only_pending_filter: bool,

    // Live DNS benchmark state
    pub is_benchmarking: bool,
    pub dns_total: usize,
    pub dns_completed: usize,
    pub dns_results: Vec<DnsProbeResult>,
    pub dns_summary: Option<DnsBenchSummary>,

    // Audit ledger & UI overlays
    pub audit_log: Vec<AuditEntry>,
    pub modal: Option<ActiveModal>,
    pub toasts: Vec<ToastMessage>,
    next_toast_id: u64,
}

impl EventEmitter<StoreEvent> for AppStore {}

impl AppStore {
    pub fn new(backend: Arc<dyn SystemBackend>) -> Self {
        let privilege = backend.privilege_level();
        let profiles = built_in_profiles();
        let default_selection = profiles
            .iter()
            .find(|p| p.kind == PresetKind::LowLatencySafe)
            .map(|p| p.tweaks.clone())
            .unwrap_or_default();

        Self {
            backend,
            route: Route::Dashboard,
            privilege,
            // Default to live mode when elevated, and safe Dry-Run simulation when unprivileged
            dry_run: !privilege.is_admin(),
            adapter: AdapterSnapshot::empty(),
            tweaks: Vec::new(),
            summary: OptimizationSummary::default(),
            is_scanning: false,
            is_applying: false,
            reboot_required: false,
            active_preset: PresetKind::LowLatencySafe,
            selected_tweaks: default_selection,
            category_filter: None,
            only_pending_filter: false,
            is_benchmarking: false,
            dns_total: default_dns_providers().len(),
            dns_completed: 0,
            dns_results: Vec::new(),
            dns_summary: None,
            audit_log: Vec::new(),
            modal: None,
            toasts: Vec::new(),
            next_toast_id: 1,
        }
    }

    pub fn navigate(&mut self, route: Route, cx: &mut Context<Self>) {
        if self.route != route {
            self.route = route;
            cx.notify();
        }
    }

    pub fn jump_to_category(&mut self, category: OptimizationCategory, cx: &mut Context<Self>) {
        self.category_filter = Some(category);
        self.route = Route::Optimizations;
        cx.notify();
    }

    pub fn set_category_filter(
        &mut self,
        category: Option<OptimizationCategory>,
        cx: &mut Context<Self>,
    ) {
        self.category_filter = category;
        cx.notify();
    }

    pub fn toggle_only_pending(&mut self, cx: &mut Context<Self>) {
        self.only_pending_filter = !self.only_pending_filter;
        cx.notify();
    }

    pub fn toggle_dry_run(&mut self, cx: &mut Context<Self>) {
        self.dry_run = !self.dry_run;
        let title = if self.dry_run {
            "Dry-Run Simulation Enabled"
        } else {
            "Live System Modification Enabled"
        };
        let detail = if self.dry_run {
            "All apply/revert actions will preview safely without modifying Windows."
        } else if self.privilege.is_admin() {
            "Apply and revert actions will write directly to HKLM & network stack."
        } else {
            "Administrator privileges are required to commit live changes."
        };
        self.push_toast(ToastKind::Info, title, Some(detail.into()), cx);
        cx.notify();
    }

    pub fn apply_preset(&mut self, preset: PresetKind, cx: &mut Context<Self>) {
        if let Some(profile) = built_in_profiles().into_iter().find(|p| p.kind == preset) {
            self.selected_tweaks = profile.tweaks;
            self.active_preset = preset;
            self.push_toast(
                ToastKind::Info,
                format!("Loaded preset: {}", profile.name),
                Some(format!("{} tweaks selected", self.selected_tweaks.len())),
                cx,
            );
            cx.notify();
        }
    }

    pub fn toggle_tweak(&mut self, id: TweakId, cx: &mut Context<Self>) {
        if !self.selected_tweaks.remove(&id) {
            self.selected_tweaks.insert(id);
        }
        self.active_preset = PresetKind::Custom;
        cx.notify();
    }

    pub fn select_all_pending(&mut self, cx: &mut Context<Self>) {
        self.selected_tweaks = self
            .tweaks
            .iter()
            .filter(|t| t.compliance == TweakCompliance::NeedsChange)
            .map(|t| t.id)
            .collect();
        self.active_preset = PresetKind::Custom;
        cx.notify();
    }

    pub fn clear_selection(&mut self, cx: &mut Context<Self>) {
        self.selected_tweaks.clear();
        self.active_preset = PresetKind::Custom;
        cx.notify();
    }

    pub fn open_modal(&mut self, modal: ActiveModal, cx: &mut Context<Self>) {
        self.modal = Some(modal);
        cx.notify();
    }

    pub fn dismiss_modal(&mut self, cx: &mut Context<Self>) {
        if self.modal.take().is_some() {
            cx.notify();
        }
    }

    pub fn dismiss_toast(&mut self, id: u64, cx: &mut Context<Self>) {
        self.toasts.retain(|t| t.id != id);
        cx.notify();
    }

    pub fn push_toast(
        &mut self,
        kind: ToastKind,
        title: impl Into<String>,
        detail: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let id = self.next_toast_id;
        self.next_toast_id += 1;

        self.toasts.push(ToastMessage {
            id,
            kind,
            title: title.into(),
            detail,
        });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }

        // Auto-dismiss after 5 seconds using GPUI's background timer
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(5)).await;
            let _ = this.update(cx, |store, cx| {
                store.toasts.retain(|t| t.id != id);
                cx.notify();
            });
        })
        .detach();

        cx.notify();
    }

    /// Triggers a UAC elevation relaunch via Win32 `ShellExecuteW("runas")`.
    pub fn request_elevation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.backend.request_elevation() {
            Ok(()) => {
                self.push_toast(
                    ToastKind::Success,
                    "Elevated instance launched",
                    Some("Closing standard-user session...".into()),
                    cx,
                );
                window.remove_window();
                cx.quit();
            }
            Err(err) => {
                self.push_toast(
                    ToastKind::Warning,
                    "Elevation cancelled",
                    Some(err.to_string()),
                    cx,
                );
            }
        }
    }

    /// Runs a full background inspection of the active physical adapter and all 27 tweaks.
    pub fn refresh_telemetry(&mut self, cx: &mut Context<Self>) {
        if self.is_scanning {
            return;
        }
        self.is_scanning = true;
        cx.notify();

        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let snapshot = backend.inspect_adapter()?;
                    let tweaks = backend.inspect_tweaks(&snapshot)?;
                    Ok::<_, netopt_core::BackendError>((snapshot, tweaks))
                })
                .await;

            let _ = this.update(cx, |store, cx| {
                store.is_scanning = false;
                store.privilege = store.backend.privilege_level();
                match result {
                    Ok((snapshot, tweaks)) => {
                        store.summary = OptimizationSummary::from_states(&tweaks);
                        let adapter_desc = snapshot
                            .primary_adapter
                            .as_ref()
                            .map(|a| a.description.clone())
                            .unwrap_or_else(|| "No active physical adapter".into());
                        store.adapter = snapshot;
                        store.tweaks = tweaks;
                        store.audit_log.insert(
                            0,
                            AuditEntry {
                                timestamp: Utc::now(),
                                operation: AuditOperation::Inspect,
                                summary: format!(
                                    "Scanned {} — {}/{} optimal ({}%)",
                                    adapter_desc,
                                    store.summary.optimal,
                                    store.summary.optimal + store.summary.needs_change,
                                    store.summary.health_score()
                                ),
                                succeeded: true,
                                details: vec![format!("Adapter: {adapter_desc}")],
                            },
                        );
                        cx.emit(StoreEvent::TelemetryUpdated);
                    }
                    Err(err) => {
                        store.push_toast(
                            ToastKind::Error,
                            "Telemetry scan failed",
                            Some(err.to_string()),
                            cx,
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Executes the currently selected optimization tweaks on a background worker thread.
    pub fn execute_selected_plan(&mut self, cx: &mut Context<Self>) {
        if self.is_applying || self.selected_tweaks.is_empty() {
            return;
        }
        if !self.dry_run && !self.privilege.is_admin() {
            self.dismiss_modal(cx);
            self.push_toast(
                ToastKind::Warning,
                "Administrator privileges required",
                Some("Click 'Elevate (UAC)' in the titlebar or enable Dry-Run simulation.".into()),
                cx,
            );
            return;
        }

        self.dismiss_modal(cx);
        self.is_applying = true;
        cx.notify();

        let backend = self.backend.clone();
        let snapshot = self.adapter.clone();
        let plan = OptimizationPlan::new(self.selected_tweaks.iter().copied(), self.dry_run);

        cx.spawn(async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move { backend.apply_plan(&snapshot, &plan) })
                .await;

            let _ = this.update(cx, |store, cx| {
                store.is_applying = false;
                match outcome {
                    Ok(report) => {
                        let ok = report.succeeded_count();
                        let fail = report.failed_count();
                        if !report.dry_run && report.reboot_required && ok > 0 {
                            store.reboot_required = true;
                        }
                        store.audit_log.insert(
                            0,
                            AuditEntry {
                                timestamp: Utc::now(),
                                operation: report.operation,
                                summary: format!(
                                    "{}: {} succeeded, {} failed",
                                    report.operation.label(),
                                    ok,
                                    fail
                                ),
                                succeeded: fail == 0,
                                details: report
                                    .results
                                    .iter()
                                    .map(|r| format!("{}: {}", r.label, r.message))
                                    .collect(),
                            },
                        );
                        let tone = if fail == 0 {
                            ToastKind::Success
                        } else {
                            ToastKind::Warning
                        };
                        store.push_toast(
                            tone,
                            if report.dry_run {
                                format!("Dry-Run completed ({ok} simulated)")
                            } else {
                                format!("Applied {ok} optimization(s)")
                            },
                            if fail > 0 {
                                Some(format!("{fail} tweak(s) reported errors — see report"))
                            } else if !report.dry_run && report.reboot_required {
                                Some("Reboot recommended for driver & TCP keys to take effect".into())
                            } else {
                                None
                            },
                            cx,
                        );
                        store.modal = Some(ActiveModal::ExecutionReport(report));
                        if !store.dry_run {
                            store.refresh_telemetry(cx);
                        }
                    }
                    Err(err) => {
                        store.push_toast(
                            ToastKind::Error,
                            "Optimization failed",
                            Some(err.to_string()),
                            cx,
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Restores all Windows network settings to factory defaults.
    pub fn execute_revert_all(&mut self, cx: &mut Context<Self>) {
        if self.is_applying {
            return;
        }
        if !self.dry_run && !self.privilege.is_admin() {
            self.dismiss_modal(cx);
            self.push_toast(
                ToastKind::Warning,
                "Administrator privileges required",
                Some("Elevate via UAC or switch to Dry-Run mode to preview revert.".into()),
                cx,
            );
            return;
        }

        self.dismiss_modal(cx);
        self.is_applying = true;
        cx.notify();

        let backend = self.backend.clone();
        let snapshot = self.adapter.clone();
        let dry_run = self.dry_run;

        cx.spawn(async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move { backend.revert_all(&snapshot, dry_run) })
                .await;

            let _ = this.update(cx, |store, cx| {
                store.is_applying = false;
                match outcome {
                    Ok(report) => {
                        let ok = report.succeeded_count();
                        let fail = report.failed_count();
                        if !report.dry_run && ok > 0 {
                            store.reboot_required = true;
                        }
                        store.audit_log.insert(
                            0,
                            AuditEntry {
                                timestamp: Utc::now(),
                                operation: AuditOperation::RevertDefaults,
                                summary: format!(
                                    "Revert defaults: {} restored, {} failed",
                                    ok, fail
                                ),
                                succeeded: fail == 0,
                                details: report
                                    .results
                                    .iter()
                                    .map(|r| format!("{}: {}", r.label, r.message))
                                    .collect(),
                            },
                        );
                        store.push_toast(
                            if fail == 0 {
                                ToastKind::Success
                            } else {
                                ToastKind::Warning
                            },
                            if report.dry_run {
                                "Dry-Run revert simulated"
                            } else {
                                "Windows network defaults restored"
                            },
                            Some("Reboot recommended for all driver settings to reset.".into()),
                            cx,
                        );
                        store.modal = Some(ActiveModal::ExecutionReport(report));
                        if !store.dry_run {
                            store.refresh_telemetry(cx);
                        }
                    }
                    Err(err) => {
                        store.push_toast(
                            ToastKind::Error,
                            "Revert failed",
                            Some(err.to_string()),
                            cx,
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Runs a live, concurrent 20-provider ICMP DNS benchmark streaming results into GPUI.
    pub fn run_dns_benchmark(&mut self, cx: &mut Context<Self>) {
        if self.is_benchmarking {
            return;
        }
        let providers = default_dns_providers();
        self.is_benchmarking = true;
        self.dns_total = providers.len();
        self.dns_completed = 0;
        self.dns_results.clear();
        self.dns_summary = None;
        cx.notify();

        let backend = self.backend.clone();
        let (tx, mut rx) = futures::channel::mpsc::unbounded::<DnsProbeResult>();

        // Background task that runs all 20 probes concurrently and streams each result
        let bench_task = cx.background_executor().spawn(async move {
            let on_progress = move |res: DnsProbeResult| {
                let _ = tx.unbounded_send(res);
            };
            backend.benchmark_dns(&providers, 3, Some(&on_progress))
        });

        // Foreground UI task receiving live updates smoothly on the GPUI executor
        cx.spawn(async move |this, cx| {
            while let Some(probe) = rx.next().await {
                let _ = this.update(cx, |store, cx| {
                    store.dns_completed += 1;
                    store.dns_results.push(probe);
                    store.dns_results.sort_by(|a, b| match (a.avg_ms, b.avg_ms) {
                        (Some(la), Some(lb)) => {
                            la.partial_cmp(&lb).unwrap_or(std::cmp::Ordering::Equal)
                        }
                        (Some(_), None) => std::cmp::Ordering::Less,
                        (None, Some(_)) => std::cmp::Ordering::Greater,
                        (None, None) => a.provider_name.cmp(&b.provider_name),
                    });
                    cx.notify();
                });
            }

            let summary = bench_task.await;
            let _ = this.update(cx, |store, cx| {
                store.is_benchmarking = false;
                store.dns_results = summary.results.clone();
                if let (Some(name), Some(ip), Some(ms)) =
                    (&summary.best_name, &summary.best_ip, summary.best_ms)
                {
                    store.push_toast(
                        ToastKind::Success,
                        format!("Fastest DNS: {name} ({ms:.1} ms)"),
                        Some(format!(
                            "Resolver {ip} benchmarked across {} servers in {:.2}s",
                            summary.results.len(),
                            summary.duration_ms as f32 / 1000.0
                        )),
                        cx,
                    );
                } else {
                    store.push_toast(
                        ToastKind::Warning,
                        "No DNS servers responded",
                        Some("ICMP echo may be blocked by your firewall or network.".into()),
                        cx,
                    );
                }
                store.dns_summary = Some(summary);
                cx.emit(StoreEvent::BenchmarkFinished);
                cx.notify();
            });
        })
        .detach();
    }

    /// Applies the chosen DNS resolver (and optional secondary) to all active adapters.
    pub fn apply_dns_resolver(
        &mut self,
        provider_name: String,
        primary_ip: String,
        secondary_ip: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if !self.dry_run && !self.privilege.is_admin() {
            self.push_toast(
                ToastKind::Warning,
                "Administrator privileges required",
                Some("Elevate via UAC to change Windows DNS client settings.".into()),
                cx,
            );
            return;
        }

        let backend = self.backend.clone();
        let dry_run = self.dry_run;

        cx.spawn(async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    backend.apply_dns(&primary_ip, secondary_ip.as_deref(), dry_run)
                })
                .await;

            let _ = this.update(cx, |store, cx| {
                match outcome {
                    Ok(msg) => {
                        store.audit_log.insert(
                            0,
                            AuditEntry {
                                timestamp: Utc::now(),
                                operation: AuditOperation::ApplyDns,
                                summary: format!("{provider_name}: {msg}"),
                                succeeded: true,
                                details: vec![msg.clone()],
                            },
                        );
                        store.push_toast(
                            ToastKind::Success,
                            format!("DNS Updated ({provider_name})"),
                            Some(msg),
                            cx,
                        );
                        if !store.dry_run {
                            store.refresh_telemetry(cx);
                        }
                    }
                    Err(err) => {
                        store.push_toast(
                            ToastKind::Error,
                            "Failed to apply DNS",
                            Some(err.to_string()),
                            cx,
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Exports a timestamped JSON snapshot of live adapter & tweak state into the user's directory.
    pub fn export_snapshot_json(&mut self, cx: &mut Context<Self>) {
        let hostname = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "WINDOWS-HOST".into());
        let snapshot = SystemSnapshot {
            schema_version: SystemSnapshot::CURRENT_SCHEMA_VERSION,
            captured_at: Utc::now(),
            hostname,
            adapter: self.adapter.clone(),
            tweaks: self.tweaks.clone(),
        };

        let filename = format!(
            "not-snapshot-{}.json",
            Utc::now().format("%Y%m%d-%H%M%S")
        );
        let export_dir = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
        let path = export_dir.join(&filename);

        match snapshot.to_pretty_json() {
            Ok(json) => match std::fs::write(&path, json) {
                Ok(()) => {
                    let display_path = path.display().to_string();
                    self.audit_log.insert(
                        0,
                        AuditEntry {
                            timestamp: Utc::now(),
                            operation: AuditOperation::ExportSnapshot,
                            summary: format!("Exported snapshot to {filename}"),
                            succeeded: true,
                            details: vec![display_path.clone()],
                        },
                    );
                    self.push_toast(
                        ToastKind::Success,
                        "System snapshot exported",
                        Some(display_path),
                        cx,
                    );
                }
                Err(err) => {
                    self.push_toast(
                        ToastKind::Error,
                        "Snapshot export failed",
                        Some(err.to_string()),
                        cx,
                    );
                }
            },
            Err(err) => {
                self.push_toast(
                    ToastKind::Error,
                    "Serialization failed",
                    Some(err.to_string()),
                    cx,
                );
            }
        }
        cx.notify();
    }
}
