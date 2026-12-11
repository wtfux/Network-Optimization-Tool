# ADR-0002: GPUI 0.3 with Native Windows 11 Mica & `WindowControlArea` Chrome

- **Status:** Accepted
- **Date:** 2026-12-11

## Context
The client needed a pure-Rust, single-executable Windows desktop UI with modern native Windows 11 aesthetics without bundling a WebView runtime or suffering WinUI 3 COM/XAML boilerplate.

## Decision
Adopt standalone **GPUI 0.3.0** (`gpui` + `gpui_platform`) with:
- Transparent custom titlebar (`TitlebarOptions { appears_transparent: true }`).
- Native Windows 11 DWM backdrop (`WindowBackgroundAppearance::MicaBackdrop` / `MicaAltBackdrop` / `Opaque`), switchable live at runtime.
- `WindowControlArea::{Drag, Min, Max, Close}` for native OS window dragging and Windows 11 Snap Layouts.
- All 4 official **Catppuccin** color schemes (**Mocha**, **Macchiato**, **Frappé**, **Latte**) accessible via a titlebar Color Palette popover and `Ctrl+T` cycling.
- Custom GPU-rendered `canvas` + `PathBuilder` health gauge and interactive `ScrollHandle`-backed right-edge scrollbars.

## Consequences
- **Positive:** Single ~13.8 MB native `.exe`, 60/120fps Direct3D 11 rendering, crisp DirectWrite (`Segoe UI`) typography, and authentic Windows 11 Mica translucency.
- **Negative:** GPUI 0.3 does not provide built-in OS scrollbars or a pre-built Fluent widget kit out of the box, requiring a bespoke design system (`components/*`) and careful Win32 re-entrancy handling on window caption controls (tracked in `DEFERRED_AND_ROADMAP.md`).
