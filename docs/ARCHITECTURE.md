# System Architecture — NOT (Network Optimization Tool)

## 1. Architectural Philosophy

**NOT** is engineered around strict **Hexagonal / Ports-and-Adapters** separation inside a Rust 2024 Cargo Workspace:

1. **Zero UI Coupling in Domain Logic:** All network optimization rules, compliance calculations, profile definitions, DNS catalogs, and audit/snapshot schemas live in `netopt-core` with zero dependency on `gpui`, `windows-sys`, or `winreg`.
2. **Swappable OS Boundary (`SystemBackend`):** Every operating system side effect passes through `netopt_core::SystemBackend` (`Send + Sync`). Production execution uses `netopt_win::WindowsBackend`; deterministic unit tests and offline simulations use `netopt_core::MockBackend`.
3. **Unidirectional Reactive UI State:** The GPUI client (`netopt-app`) centralizes all mutable application state inside a single GPUI `Entity<AppStore>`. Views are pure render functions over immutable reads of `AppStore` and global `AppTheme`; mutations dispatch methods on `AppStore` which offload blocking OS I/O onto `cx.background_executor()`.

---

## 2. Workspace Crate Topology

```mermaid
flowchart TD
    subgraph UI["Presentation Layer (crates/netopt-app -> NOT.exe)"]
        Main["main.rs (GPUI 0.3 Bootstrap & WindowOptions)"]
        Shell["shell.rs (NetOptShell + ScrollAreaState + Key Actions)"]
        Store["state.rs (Entity<AppStore> + Async Task Orchestrator)"]
        Views["views/* (Dashboard, Optimizations, DNS Bench, Audit, Settings)"]
        Components["components/* (Titlebar, PalettePopover, Sidebar, Gauge, Scrollbar, Modal, Toast)"]
        Theme["theme.rs (Global AppTheme: Catppuccin Mocha/Macchiato/Frappé/Latte + BackdropMaterial)"]
        Assets["assets.rs (Embedded SVG + build.rs 64px PNG)"]
    end

    subgraph OS["Windows System Layer (crates/netopt-win)"]
        WinBackend["WindowsBackend (impl SystemBackend)"]
        Priv["privilege.rs (Win32 TokenElevation + ShellExecuteW)"]
        Reg["registry.rs (Typed winreg HKLM + NIC GUID Resolver)"]
        Adapter["adapter.rs (Consolidated Hidden Telemetry Query)"]
        Tweaks["tweaks.rs (27-Tweak Inspect / Apply / Revert Engine)"]
        Dns["dns.rs (Concurrent Win32 IcmpSendEcho + Set-DnsClientServerAddress)"]
        Cmd["command.rs (CREATE_NO_WINDOW Subprocess Runner)"]
    end

    subgraph Core["Pure Domain Layer (crates/netopt-core)"]
        Trait["backend.rs (SystemBackend trait + MockBackend + BackendError)"]
        Opt["optimization.rs (27 TweakSpec Catalog, Compliance, Health Score)"]
        Profiles["profile.rs (CompetitiveFull, LowLatencySafe, BalancedWorkstation)"]
        DnsModel["dns.rs (20 Gaming DNS Providers, LatencyTier, Summary)"]
        Audit["audit.rs (AuditEntry, ExecutionReport, SystemSnapshot JSON)"]
        AdapterModel["adapter.rs (PhysicalAdapter, IpConfiguration, BluetoothState)"]
    end

    Main --> Shell
    Shell --> Store
    Shell --> Views
    Shell --> Components
    Views --> Components
    Store --> Trait
    Main --> WinBackend
    WinBackend --> Trait
    WinBackend --> Priv
    WinBackend --> Reg
    WinBackend --> Adapter
    WinBackend --> Tweaks
    WinBackend --> Dns
    Adapter --> Cmd
    Tweaks --> Reg
    Tweaks --> Cmd
    Dns --> Cmd
    WinBackend --> Core
```

### Dependency Rules (Enforced by `Cargo.toml`)

| Crate | Allowed Internal Deps | OS / GPU Deps | Purpose |
| :--- | :--- | :--- | :--- |
| `netopt-core` | None | None | Pure domain types, compliance math, catalogs, serialization, `SystemBackend` trait |
| `netopt-win` | `netopt-core` | `windows-sys`, `winreg` | Concrete Windows OS adapter implementing `SystemBackend` |
| `netopt-app` | `netopt-core`, `netopt-win` | `gpui`, `gpui_platform` | GPUI desktop UI shell, components, views, `build.rs` icon/version packaging |

---

## 3. Concurrency & Threading Model

A primary failure mode of desktop system utilities is blocking the UI thread on Registry scans, `netsh`, PowerShell, or network pings. **NOT** enforces a strict two-tier threading contract:

```mermaid
sequenceDiagram
    participant UI as GPUI Foreground Thread (60/120fps)
    participant Store as Entity<AppStore>
    participant BG as GPUI Background Executor Pool
    participant Win as WindowsBackend (Win32 / HKLM / ICMP)

    UI->>Store: Click "Run 20-Server Benchmark"
    Store->>Store: is_benchmarking = true; cx.notify()
    Store->>BG: cx.background_executor().spawn(benchmark_dns)
    activate BG
    BG->>Win: std::thread::scope (20 parallel IcmpSendEcho threads)
    loop As each DNS resolver completes
        Win-->>BG: on_progress(DnsProbeResult)
        BG-->>UI: futures::channel::mpsc::unbounded_send(probe)
        UI->>Store: push + sort dns_results; dns_completed += 1; cx.notify()
    end
    Win-->>BG: DnsBenchSummary
    deactivate BG
    BG-->>UI: bench_task.await
    UI->>Store: is_benchmarking = false; push_toast(); cx.emit(BenchmarkFinished)
```

- **Telemetry Scans (`refresh_telemetry`):** Dispatched on `cx.background_executor().spawn(...)`. Performs adapter discovery + all 27 tweak reads off-thread, then updates `AppStore` via weak-entity `this.update(cx, ...)`.
- **Apply / Revert Transactions (`execute_selected_plan`, `execute_revert_all`):** Run off-thread, produce a structured `ExecutionReport` with per-tweak `succeeded`/`message` outcomes, append to `audit_log`, trigger a toast notification, open `ActiveModal::ExecutionReport`, and automatically kick off a post-transaction `refresh_telemetry` when not in Dry-Run mode.
- **Toast Auto-Dismissal:** Uses GPUI's non-blocking `cx.background_executor().timer(Duration::from_secs(5)).await` so transient notifications clean themselves up without polling timers.

---

## 4. Domain Model Highlights (`netopt-core`)

### 4.1 Compliance & Health Score Calculation
`OptimizationSummary::from_states(&[TweakState])` classifies every inspected tweak into `Optimal`, `NeedsChange`, or `NotApplicable` (for example, `DisableBluetooth` on a desktop motherboard without Bluetooth hardware). The radial posture score explicitly excludes `NotApplicable` items:

$$\text{health\_score} = \text{round}\left(\frac{\text{optimal}}{\text{optimal} + \text{needs\_change}} \times 100\right)$$

### 4.2 Snapshot & Audit Portability
`SystemSnapshot` is versioned (`schema_version: 1`) and serializes to indented JSON (`not-snapshot-YYYYMMDD-HHMMSS.json`) via `serde_json::to_string_pretty`. This allows enterprise teams to archive pre-change baselines, diff machine states across fleets, or feed telemetry into external compliance tooling.

---

## 5. Extension Contracts

The workspace is intentionally structured so future capabilities drop in with minimal blast radius:

1. **Adding a New System Tweak:**
   - Add a variant to `TweakId` and its declarative `TweakSpec` entry in `crates/netopt-core/src/optimization.rs`.
   - Implement its inspect, apply, and revert arms in `crates/netopt-win/src/tweaks.rs`.
   - The Dashboard compliance matrix, Health Gauge, Optimizations filterable list, presets, modals, and JSON snapshots incorporate it automatically.
2. **Adding a Headless CLI (`crates/not-cli`) or Windows Service (`crates/not-svc`):**
   - Depend directly on `netopt-core` and `netopt-win`. Zero GPUI dependencies are pulled in.
3. **Adding Remote Fleet Management:**
   - Implement `SystemBackend` over gRPC/WinRM/SSH in a new crate (e.g., `crates/netopt-remote`) and inject it into `AppStore::new(Arc::new(remote_backend))`.
