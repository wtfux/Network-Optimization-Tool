# Deferred Items, Known Edge Cases & Enterprise Roadmap

This ledger transparently documents everything intentionally deferred during initial delivery, known platform edge cases observed during testing, and recommended phases for future enterprise hardening.

---

## 1. Known Edge Cases Observed & Deferred

### 1.1 GPUI 0.3 Win32 `RefCell already borrowed` Re-Entrancy on Window Controls
- **Observed Behavior:** During live testing of `netopt-app`, GPUI logged a recoverable `ERROR` in `gpui-0.3.0/src/window.rs:2586 -> 2598`:
  `hit-testing window controls for window WindowId(1v1): RefCell already borrowed`
- **Root Cause:** In `components/titlebar.rs`, the Minimize, Maximize, and Close buttons carry both `.window_control_area(WindowControlArea::{Min, Max, Close})` and synchronous `.on_click(|_, window, _| window.minimize_window() / zoom_window() / remove_window())` (and similarly `ShellExecuteW` for UAC elevation). When Win32 executes those calls synchronously inside GPUI's `dispatch_event`, Windows immediately pumps `WM_NCHITTEST` / `WM_PAINT` on the same thread while `App` is still mutably borrowed.
- **Recommended Fix:** Defer `minimize_window()`, `zoom_window()`, `remove_window()`, and `request_elevation()` via `cx.defer(...)` or `window.defer(cx, ...)` (or rely purely on `WindowControlArea` hit-testing for caption buttons where supported on Windows).

### 1.2 ICMP Echo vs. True UDP/53 DNS Resolution Timing
- **Current Behavior:** `netopt-win/src/dns.rs` measures Win32 `IcmpSendEcho` round-trip time to each DNS server IP (exact parity with `Test-Connection` in `.ref/Network Optimization Tool.bat`).
- **Trade-Off:** Some public resolvers or corporate firewalls deprioritize or drop ICMP echo packets even when UDP/53 DNS queries respond rapidly.
- **Recommended Enhancement:** Add a selectable probe mode in the DNS Benchmark view: **ICMP Echo (Network RTT)** vs. **UDP Port 53 Query (Real DNS Resolution Time)** using a minimal raw DNS `A`-record query packet to `cloudflare.com` / `one.one.one.one`.

### 1.3 Editable Static IP Form Inputs
- **Current Behavior:** `StaticIpPlan` is fully modeled in `netopt-core` and supported by `netopt-win/src/tweaks.rs` (defaulting to `<a.b.c>.10`, `255.255.255.0`, detected Gateway, `1.1.1.1`, `1.0.0.1` matching the `.bat` script).
- **Deferred:** Interactive GPUI text input fields allowing custom Static IPv4, Subnet Mask, Gateway, and Primary/Secondary DNS overrides prior to apply.

---

## 2. Deferred Native & Enterprise Features

### Phase 1 — Pure Win32 Telemetry & Zero-PowerShell Mode
- Replace the consolidated PowerShell adapter/Bluetooth telemetry call in `crates/netopt-win/src/adapter.rs` with 100% native Win32 APIs:
  - `GetAdaptersAddresses` (`Win32_NetworkManagement_IpHelper`) for adapters, GUIDs, IPv4, gateway, DNS, and DHCP flags.
  - `SetupDiGetClassDevsW` / `CM_Get_DevNode_Status` (`Win32_Devices_DeviceAndDriverInstallation`) for Bluetooth PnP state.
  - Win32 Service Control Manager (`OpenSCManagerW` / `ChangeServiceConfigW` / `ControlService`) for `bthserv`.
- **Benefit:** Cuts adapter scan latency from ~200 ms to `< 10 ms` and eliminates all dependency on `powershell.exe` (critical in locked-down enterprise environments where PowerShell is restricted by AppLocker/WDAC).

### Phase 2 — Snapshot Diffing & Automatic Pre-Apply Restore Points
- **Automatic Backup Before Apply:** Automatically save a `not-snapshot-<timestamp>.json` into `%LOCALAPPDATA%\NOT\snapshots\` before any live apply transaction.
- **One-Click Point-in-Time Rollback:** Add a "Restore From Snapshot" button in Snapshots & Revert that replays the exact previous values rather than only resetting to hardcoded Windows defaults.
- **Windows System Restore Point:** Optionally create a native Windows System Restore Point (`SRSetRestorePointW`) before modifying HKLM driver keys.

### Phase 3 — Multi-Adapter Selection & Persistent User Preferences
- **Multi-NIC Selector:** Allow selecting among multiple active physical adapters (e.g., dual Ethernet or Ethernet + Wi-Fi) instead of auto-selecting the first non-virtual `Up` adapter.
- **Persistent Config (`%APPDATA%\NOT\config.toml`):** Persist chosen Catppuccin flavor, Windows 11 Mica backdrop material, last active preset, custom profile selections, and window geometry across restarts.

### Phase 4 — Production Distribution & Security Hardening
- **Code Signing (Authenticode):** Sign `NOT.exe` with an EV/OV code-signing certificate so Windows SmartScreen and UAC display a verified publisher rather than "Unknown Publisher".
- **Installer / Winget Packaging:** Package via WiX Toolset (`.msi`) or Inno Setup with optional Start Menu shortcut and `requireAdministrator` manifest toggle for IT fleet deployments.
- **Headless CLI Crate (`crates/not-cli`):** Expose `NOT-cli.exe inspect --json`, `NOT-cli.exe apply --profile low-latency-safe`, and `NOT-cli.exe dns-bench` for Group Policy / Intune / RMM automation using the existing `netopt-core` and `netopt-win` crates.
