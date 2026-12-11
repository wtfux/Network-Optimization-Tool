# ADR-0001: Three-Crate Workspace with `SystemBackend` Trait Boundary

- **Status:** Accepted
- **Date:** 2026-12-11

## Context
Porting `.ref/Network Optimization Tool.bat` into a single monolithic Rust binary would mix HKLM registry mutations, Win32 FFI, PowerShell/netsh orchestration, and GPUI view rendering in one crate. That tightly couples UI iteration to elevated Windows state and prevents headless automation or unit testing.

## Decision
Structure the repository as a three-crate Cargo workspace:
1. `netopt-core` — Pure domain models, 27-tweak catalog, presets, DNS metadata, audit/snapshot schemas, and the `SystemBackend` (`Send + Sync`) trait + `MockBackend`.
2. `netopt-win` — Native Windows implementation (`WindowsBackend`) using `windows-sys`, `winreg`, and hidden subprocesses.
3. `netopt-app` — GPUI 0.3 desktop client (`NOT.exe`) depending on `netopt-core` and injecting `Arc<WindowsBackend>` at startup.

## Consequences
- **Positive:** Domain rules, compliance scoring, preset integrity, and elevation guards are unit-tested deterministically without touching the Windows Registry (`cargo test-all`). Future CLI (`not-cli`) or Windows Service (`not-svc`) frontends can reuse `netopt-core` + `netopt-win` with zero GPU/UI dependencies.
- **Negative:** Adding a new tweak touches two crates (`netopt-core` for the spec and `netopt-win` for OS execution).
