# NOT — Network Optimization Tool

![alt text](image.png)

A production-grade Windows network optimization, telemetry, and DNS benchmarking desktop client built in Rust with **GPUI 0.3** (`gpui` + `gpui_platform`). Replaces `.ref/Network Optimization Tool.bat` with a fast, native-feeling, single-executable (`NOT.exe`) Windows 11 application.

## Workspace Organization

```text
Network Optimization Tool/
├── Cargo.toml                         # Workspace root, shared dependencies, lints, LTO release profile
├── Cargo.lock                         # Reproducible dependency lockfile
├── .gitignore                         # Clean Rust/Windows & snapshot ignores
├── .cargo/config.toml                 # Workspace build aliases (`cargo app`, `cargo build-release`, etc.)
├── assets/
│   └── icon.webp                      # Master app icon (compiled to 7-size Win32 ICO + 64px titlebar PNG)
├── docs/                              # Enterprise engineering docs (Architecture, Internals, GPUI, Ops, ADRs)
├── .ref/
│   └── Network Optimization Tool.bat  # Original reference script
└── crates/
    ├── netopt-core/                   # Pure platform-independent domain model & SystemBackend trait
    │   └── src/
    │       ├── adapter.rs             # PhysicalAdapter, AdapterType, IpConfiguration, BluetoothState
    │       ├── optimization.rs        # Canonical 27-tweak catalog, categories, compliance, plan diff
    │       ├── dns.rs                 # 20-provider gaming DNS catalog, probe metrics & latency tiers
    │       ├── profile.rs             # Built-in profiles (Low-Latency Safe, Competitive Full, Balanced)
    │       ├── audit.rs               # Audit ledger, ExecutionReport, exportable JSON SystemSnapshot
    │       └── backend.rs             # SystemBackend trait + deterministic MockBackend for unit tests
    ├── netopt-win/                    # Native Windows OS layer implementing SystemBackend
    │   └── src/
    │       ├── privilege.rs           # Win32 OpenProcessToken elevation check & ShellExecuteW("runas")
    │       ├── registry.rs            # Typed winreg HKLM reader/writer & NIC class GUID resolver
    │       ├── adapter.rs             # Consolidated hidden telemetry query + NIC registry resolution
    │       ├── tweaks.rs              # Complete 1:1 inspect/apply/revert engine for all 27 settings
    │       ├── dns.rs                 # Concurrent Win32 IcmpSendEcho benchmark (~1–2s for 20 servers)
    │       └── command.rs             # CREATE_NO_WINDOW hidden subprocess helpers
    └── netopt-app/                    # GPUI 0.3 Desktop Client (outputs `NOT.exe`)
        ├── build.rs                   # Generates multi-res app.ico (ID 1), VS_VERSION_INFO, titlebar PNG
        └── src/
            ├── main.rs                # GPUI bootstrap (1260×940), Mica backdrop, transparent titlebar
            ├── assets.rs              # Embedded SVG & PNG AssetSource (zero external runtime files)
            ├── theme.rs               # Official Catppuccin themes (Mocha, Macchiato, Frappé, Latte) + Mica
            ├── actions.rs             # Typed GPUI actions & Windows keyboard shortcuts
            ├── state.rs               # Reactive Entity<AppStore> + background executor async tasks
            ├── shell.rs               # Root NetOptShell view with scrollbars, modal & toast layers
            ├── components/            # Custom canvas gauge, frameless titlebar, Catppuccin palette popover, scrollbar, sidebar, primitives
            └── views/                 # Overview, Optimizations, DNS Benchmark, Snapshots & Revert, Preferences
```

## Key Capabilities

- **Native Windows 11 Experience & Catppuccin Themes:** Frameless custom titlebar with GPUI 0.3 `WindowControlArea::{Drag, Min, Max, Close}` (supporting Aero Snap & Windows 11 Snap Layouts), a titlebar Color Palette picker for all 4 official **Catppuccin** themes (**Mocha**, **Macchiato**, **Frappé**, **Latte**), live-switchable **Windows 11 Mica / Mica Alt / Opaque** backdrop materials, embedded 7-size Win32 `.ico` (Resource ID `1`), and `VS_VERSION_INFO` Explorer/Task Manager metadata.
- **Custom GPU Vector UI:** Radial Optimization Posture Gauge rendered on GPU via `canvas` + `PathBuilder`, themed interactive right-edge scrollbars across every scrolling section and sub-section, embedded vector icons, and animated telemetry indicators.
- **Zero-Freeze Concurrency:** All Windows registry scans, `netsh`/PowerShell queries, and 20-server Win32 `IcmpSendEcho` DNS probes run off the UI thread via `cx.background_executor()`, streaming live updates into `Entity<AppStore>`.
- **Enterprise Safety:** Launches cleanly as a Standard User in **Dry-Run Simulation** mode for safe read-only inspection and DNS benchmarking, supports 1-click in-app **UAC Elevation**, exports timestamped JSON snapshots (`not-snapshot-<timestamp>.json`), and provides full factory-default rollback.

## Build & Run

```powershell
# Run workspace unit tests
cargo test-all

# Lint workspace
cargo clippy --workspace --all-targets

# Run debug build
cargo app

# Build optimized standalone release executable (target/release/NOT.exe)
cargo build-release
```

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+1` – `Ctrl+5` | Switch workspace views |
| `Ctrl+R` | Rescan active NIC & HKLM registry |
| `Ctrl+T` | Cycle Catppuccin flavor (Mocha / Macchiato / Frappé / Latte) |
| `Ctrl+D` | Toggle Dry-Run Simulation mode |
| `Escape` | Dismiss active modal dialog |
| `Ctrl+Q` | Quit NOT |

## Engineering Documentation

Full enterprise documentation lives in [`docs/`](./docs/README.md):

- **[System Architecture](./docs/ARCHITECTURE.md)** — Crate topology, dependency inversion, threading & data flow
- **[Windows Internals](./docs/WINDOWS_INTERNALS.md)** — Win32 APIs, all 27 HKLM registry/netsh specs, ICMP probing, UAC model
- **[GPUI Design System](./docs/GPUI_DESIGN_SYSTEM.md)** — DWM Mica, `WindowControlArea`, GPU canvas gauge, scrollbar & layout invariants
- **[Release & Operations](./docs/RELEASE_AND_OPERATIONS.md)** — `build.rs` ICO/VersionInfo pipeline, LTO profile & verification runbook
- **[Deferred Items & Roadmap](./docs/DEFERRED_AND_ROADMAP.md)** — Known edge cases & phased enterprise expansion backlog
- **[Architecture Decision Records](./docs/adr/)** — MADR records for key architectural choices

## Extension Points

- **Adding a new tweak:** Add a variant to `TweakId` + spec in `netopt_core::default_tweak_specs()`, then implement inspect/apply/revert in `crates/netopt-win/src/tweaks.rs`. The UI matrix, compliance gauge, presets, and JSON snapshots pick it up automatically.
- **Updating the app icon:** Replace `assets/icon.webp` and rebuild — `crates/netopt-app/build.rs` automatically regenerates the multi-resolution Windows `.ico` and 64×64 titlebar PNG.
- **Adding a CLI or Windows Service frontend:** Depend on `netopt-core` and `netopt-win` in a new crate under `crates/` with zero UI coupling.
