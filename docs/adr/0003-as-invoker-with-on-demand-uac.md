# ADR-0003: `asInvoker` Launch with Dry-Run Default and On-Demand UAC Elevation

- **Status:** Accepted
- **Date:** 2026-12-11

## Context
The reference `.bat` script aborted immediately if `net session` failed. Embedding a `requireAdministrator` Windows manifest forces a UAC prompt on every launch—even when a user only wants to inspect adapter telemetry, export a JSON snapshot, or benchmark DNS latency—and creates friction during local development (`cargo app`).

## Decision
Keep the default Windows manifest at `asInvoker` (via `gpui`'s built-in `windows-manifest` DPI manifest) and implement:
1. Instant Win32 `OpenProcessToken` + `TokenElevation` detection at startup.
2. Automatic **Dry-Run Simulation Mode** when running as a Standard User, allowing safe read-only telemetry inspection, DNS benchmarking, and optimization plan previews.
3. One-click **Elevate (UAC)** in the titlebar and Preferences view via Win32 `ShellExecuteW(..., "runas", ...)`, closing the standard-user instance once the elevated process launches.

## Consequences
- **Positive:** Zero-friction startup, safe exploration for non-admin users, and smooth local dev workflow.
- **Negative:** Applying live HKLM/DNS changes from a non-elevated session requires one extra click (UAC relaunch) unless the user launches `NOT.exe` as Administrator directly.
