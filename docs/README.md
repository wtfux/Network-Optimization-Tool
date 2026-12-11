# NOT — Engineering Documentation

Welcome to the technical documentation suite for **NOT (Network Optimization Tool)**. This directory follows enterprise engineering documentation standards: system architecture specifications, OS-level internals, UI framework patterns, operational runbooks, deferred backlog tracking, and immutable **Architecture Decision Records (ADRs)**.

---

## Documentation Index

| Document | Scope & Audience |
| :--- | :--- |
| **[ARCHITECTURE.md](./ARCHITECTURE.md)** | Workspace crate topology, dependency inversion (`SystemBackend`), unidirectional reactive state (`Entity<AppStore>`), concurrency model, and extension contracts. |
| **[WINDOWS_INTERNALS.md](./WINDOWS_INTERNALS.md)** | Complete Win32 API usage (`OpenProcessToken`, `ShellExecuteW`, `IcmpSendEcho`), HKLM registry schema for all 27 tweaks, NIC class GUID resolution, `netsh`/PowerShell/PnP execution, and UAC privilege boundary. |
| **[GPUI_DESIGN_SYSTEM.md](./GPUI_DESIGN_SYSTEM.md)** | GPUI 0.3 rendering architecture, Direct3D 11 + DirectWrite, Windows 11 DWM Mica backdrop, `WindowControlArea` Snap Layouts, custom `canvas` + `PathBuilder` vector gauge, interactive scrollbar mechanics, theme tokens, and keybindings. |
| **[RELEASE_AND_OPERATIONS.md](./RELEASE_AND_OPERATIONS.md)** | Build pipeline, `build.rs` multi-resolution `.ico` & `VS_VERSION_INFO` generation, Cargo LTO release profile, offline/CI build procedures, testing strategy, and runtime diagnostics. |
| **[DEFERRED_AND_ROADMAP.md](./DEFERRED_AND_ROADMAP.md)** | Transparent engineering ledger of deferred features, known GPUI/Windows edge cases (including Win32 `RefCell` re-entrancy), and phased enterprise roadmap. |

## Architecture Decision Records (`adr/`)

Immutable records documenting *why* major technical decisions were made, what alternatives were evaluated, and what trade-offs were accepted:

- **[ADR-0001](./adr/0001-workspace-crate-separation.md):** Three-crate Cargo workspace with `SystemBackend` trait boundary
- **[ADR-0002](./adr/0002-gpui-0-3-windows-native-chrome.md):** GPUI 0.3 (`gpui` + `gpui_platform`) with native Windows 11 Mica & `WindowControlArea` chrome
- **[ADR-0003](./adr/0003-as-invoker-with-on-demand-uac.md):** Standard-user launch (`asInvoker`) with Dry-Run default and on-demand UAC elevation
- **[ADR-0004](./adr/0004-concurrent-win32-icmp-dns-probing.md):** Concurrent Win32 `IcmpSendEcho` DNS latency probing over sequential PowerShell `Test-Connection`
