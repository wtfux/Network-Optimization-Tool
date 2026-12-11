# Release, Build Pipeline & Operations Runbook

## 1. Build Prerequisites (Windows)

- **Rust Toolchain:** Rust 1.85+ (verified on `rustc 1.100.1`, Edition 2024).
- **Visual Studio Build Tools (MSVC):** `link.exe`, Windows SDK (`rc.exe` resource compiler, `d3d11.lib`, `dwrite.lib`, `iphlpapi.lib`).
- **Offline Builds:** All dependencies are locked in `Cargo.lock`. Once fetched (`cargo fetch`), all commands support `--offline`.

---

## 2. Build-Time Asset & PE Resource Pipeline (`crates/netopt-app/build.rs`)

Every build of `NOT.exe` automatically executes `crates/netopt-app/build.rs`:

1. **Change Tracking:** Emits `cargo:rerun-if-changed=<workspace>/assets/icon.webp`.
2. **Decode & Square Normalize:** Opens `assets/icon.webp` (3.1 MB WebP) via `image` and center-crops if non-square.
3. **Titlebar Icon Generation:** Downsamples to a crisp 64×64 PNG (`FilterType::Lanczos3`) written to `OUT_DIR/titlebar_icon.png` (~5 KB) and compiled into `EmbeddedAssets`.
4. **Multi-Resolution Windows `.ico` Generation:** Writes a spec-compliant PNG-compressed `.ico` container containing 7 frames (`16, 24, 32, 48, 64, 128, 256` px) to `OUT_DIR/app.ico`.
5. **Win32 Resource Compilation:** Generates `OUT_DIR/app_resources.rc` containing:
   - `1 ICON "app.ico"` (Resource ID `1`, consumed by Explorer, Taskbar, Alt+Tab, and `gpui_platform_windows::load_icon()`).
   - `1 VERSIONINFO` populated with `ProductName = "NOT"`, `FileDescription = "NOT - Network Optimization Tool"`, `OriginalFilename = "NOT.exe"`, and `FileVersion` synced from `CARGO_PKG_VERSION`.
   - Note: Resource strings use pure ASCII (`-` rather than UTF-8 em-dash `—`) because `rc.exe` defaults to the active ANSI code page unless `#pragma code_page(65001)` is declared.
   - Compiled and linked via `embed_resource::compile(..., NONE).manifest_optional()`, which merges cleanly alongside `gpui`'s built-in `windows-manifest` DPI manifest resource (`RT_MANIFEST` ID `1`).

---

## 3. Release Profile & Binary Characteristics

Configured in workspace `Cargo.toml`:

```toml
[profile.release]
lto = "thin"
codegen-units = 1
strip = "symbols"
opt-level = 3
```

- **Console Suppression:** `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` in `crates/netopt-app/src/main.rs` hides the Windows console window in release builds while preserving `tracing_subscriber` stdout diagnostics in debug builds.
- **Output Artifact:** `target/release/NOT.exe` (~13.8 MB standalone single-file executable, zero external DLLs or asset folders).

---

## 4. Standard Verification Commands

```powershell
# 1. Static analysis & workspace lints (enforces clippy::unwrap_used = "warn")
cargo clippy --workspace --all-targets

# 2. Domain & backend unit tests (6 tests covering adapter classification, static IP derivation,
#    health score math, elevation guards, preset coverage, and DNS benchmark sorting)
cargo test-all

# 3. Clean release build
cargo clean
cargo build-release

# 4. Inspect Windows PE VersionInfo metadata
(Get-Item .\target\release\NOT.exe).VersionInfo | Format-List
```

---

## 5. Runtime Diagnostics & Logging

In debug builds (`cargo app`), set `RUST_LOG` to inspect GPUI / Direct3D11 / DirectWrite initialization:

```powershell
$env:RUST_LOG = "info,gpui_platform_windows=debug"
cargo app
```
