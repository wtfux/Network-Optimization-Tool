# GPUI 0.3 Design System & UI Architecture (`netopt-app`)

**NOT** is built on standalone **GPUI 0.3.0** (`gpui` + `gpui_platform`) targeting Windows Direct3D 11 (`gpui_renderer_d3d11`) and DirectWrite (`Segoe UI`).

---

## 1. Window Chrome & Native Windows 11 Integration

### 1.1 Frameless Custom Titlebar with Native Snap Layouts
`main.rs` opens the window (`1260 × 940`, minimum `900 × 620`) with:
- `TitlebarOptions { appears_transparent: true, .. }`
- `WindowBackgroundAppearance::MicaBackdrop`

Inside `components/titlebar.rs`, regions are tagged with GPUI 0.3's `WindowControlArea`:
- `WindowControlArea::Drag` — Enables native Win32 window dragging and Aero Shake/Snap.
- `WindowControlArea::Min` / `WindowControlArea::Close` — Native OS hit-testing.
- `WindowControlArea::Max` — Tells Windows `WM_NCHITTEST` to return `HTMAXBUTTON`, enabling native **Windows 11 Snap Layouts** when hovering the maximize button.

### 1.2 Catppuccin Theme Engine & Live DWM Backdrop Switching
`AppTheme` implements all **4 official Catppuccin flavors** (**Mocha**, **Macchiato**, **Frappé**, **Latte**) with their default palettes, paired with three Windows 11 DWM backdrop modes (`BackdropMaterial::{Mica, MicaAlt, Opaque}`).
- Clicking the **Color Palette** icon in the titlebar opens a floating `palette_popover` for instant 1-click flavor switching.
- When `Mica` or `MicaAlt` is active, outer shell surfaces (`app_bg`, `titlebar_bg`, `sidebar_bg`) use calibrated alpha channels (`0xCC`–`0xDD`) over Catppuccin `Base`, `Crust`, and `Mantle` so desktop wallpaper luminance subtly bleeds through without sacrificing text contrast.
- Switching backdrop mode calls `window.set_background_appearance(mat.to_gpui())` + `window.refresh()` live with zero restart.

---

## 2. Custom GPU-Rendered Components

### 2.1 Radial Compliance Gauge (`components/gauge.rs`)
Rather than shipping static images or text percentages, `health_gauge(score, &theme)` renders directly onto the GPU scene graph using GPUI's `canvas` + `PathBuilder`:
- Samples 72-segment circular arcs with `StrokeOptions { line_width: 9.0, line_cap: LineCap::Round, .. }`.
- Paints a full 360° background track followed by an active arc sweeping clockwise from 12 o'clock (`-π/2`), color-coded by compliance tier using Catppuccin semantic tokens (`>=85%` Green, `>=50%` Mauve Accent, `<50%` Yellow).

### 2.2 Themed Interactive Vertical Scrollbar (`components/scrollbar.rs`)
GPUI's `overflow_y_scroll()` handles wheel scrolling natively without drawing OS scrollbars. `components/scrollbar.rs` adds a matching, click-and-drag right-edge scrollbar across **every** scrolling view and sub-section:
- **Zero 1-Frame Lag:** Because the scrollbar `canvas` paints *after* its sibling `.track_scroll(&handle)` completes layout/prepaint, `handle.bounds()`, `handle.max_offset()`, and `handle.offset()` are always current on the first frame.
- **Auto-Hide on Non-Overflow:** Renders only when `max_offset.y > 1.0`.
- **Full Pointer Interaction:** Registers `MouseDownEvent`, `MouseMoveEvent`, and `MouseUpEvent` handlers inside `canvas` paint to support both track-jump clicking and smooth thumb dragging via `Rc<Cell<Option<f32>>>` grab offsets.
- **Coverage:** Persistent `ScrollAreaState` handles are owned by `NetOptShell` for Overview, Optimizations, DNS Benchmark, Snapshots & Revert page, Session Audit Log sub-section, Preferences, and the Execution Report modal sub-section.

### 2.3 Embedded Vector & Raster Asset Pipeline (`assets.rs`)
`EmbeddedAssets` implements `gpui::AssetSource` with zero external runtime files:
- 19 minimal Lucide-style stroke SVG icons (including `palette.svg` for the Catppuccin theme picker) embedded as `&'static str` byte slices (tinted dynamically via `.text_color(...)`).
- Compact 64×64 PNG app icon generated at compile time by `build.rs` into `OUT_DIR/titlebar_icon.png` and rendered via `img("icons/app_icon.png")`.

### 2.4 Animations (`components/primitives.rs`)
`spinning_icon` uses `AnimationExt::with_animation` (`Duration::from_millis(900).repeat()`) + `Transformation::rotate(percentage(delta))` to provide smooth GPU-composited feedback during live telemetry scans.

---

## 3. Flexbox Layout Rules for GPUI / Taffy

Because GPUI uses Taffy flexbox where `overflow_y_scroll()` leaves `overflow_x` unconstrained by default, all scrollable views and reusable cards follow a strict constraint invariant:
- Every scroll container sets `.w_full().min_w_0().overflow_y_scroll().pr_7()`.
- `card(&theme)` sets `.w_full().min_w_0()`.
- Flex rows containing dynamic text alongside fixed badges/timestamps apply `.flex_1().min_w_0()` (and `.truncate()` where single-line) on text children so long strings wrap or clip cleanly instead of stretching parent cards past the viewport edge.

---

## 4. Global Actions & Keyboard Shortcuts (`actions.rs`)

All shortcuts are bound via `gpui::actions!` + `cx.bind_keys(...)` and handled on the focused `NetOptShell` root:

| Shortcut | GPUI Action | Behavior |
| :--- | :--- | :--- |
| `Ctrl+1` .. `Ctrl+5` | `Navigate*` | Instant route switch across all 5 views |
| `Ctrl+R` | `RefreshTelemetry` | Triggers async NIC + 27-tweak HKLM rescan |
| `Ctrl+T` | `CycleTheme` | Cycles Catppuccin flavors (Mocha → Macchiato → Frappé → Latte) |
| `Ctrl+D` | `ToggleDryRun` | Toggles Dry-Run simulation vs. Live mode |
| `Escape` | `DismissModal` | Closes active confirmation or report modal |
| `Ctrl+Q` | `QuitApp` | Exits cleanly |
