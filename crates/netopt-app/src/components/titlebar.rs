use crate::components::primitives::{BadgeTone, badge, icon, spinning_icon};
use crate::state::AppStore;
use crate::theme::AppTheme;
use gpui::{Context, Entity, IntoElement, Window, WindowControlArea, div, img, prelude::*, px};

/// Native-feeling Windows 11 custom frameless titlebar.
///
/// Uses GPUI 0.3's `WindowControlArea::{Drag, Min, Max, Close}` so the OS handles
/// window dragging, Aero Snap, and Windows 11 Snap Layouts natively on hover!
pub fn render_titlebar(
    store_entity: &Entity<AppStore>,
    palette_open: bool,
    window: &Window,
    cx: &mut Context<crate::shell::NetOptShell>,
) -> impl IntoElement {
    let theme = AppTheme::current(cx).clone();
    let store = store_entity.read(cx);
    let is_admin = store.privilege.is_admin();
    let dry_run = store.dry_run;
    let is_scanning = store.is_scanning;
    let is_maximized = window.is_maximized();

    let store_elevate = store_entity.clone();
    let store_refresh = store_entity.clone();
    let store_dry = store_entity.clone();

    div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(40.0))
        .w_full()
        .bg(theme.titlebar_bg)
        .border_b_1()
        .border_color(theme.border_subtle)
        // Left: Brand + drag region
        .child(
            div()
                .flex()
                .items_center()
                .flex_1()
                .h_full()
                .pl_3()
                .gap_2()
                .window_control_area(WindowControlArea::Drag)
                .child(
                    img("icons/app_icon.png")
                        .size(px(22.0))
                        .rounded_md()
                        .flex_none(),
                )
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.text_primary)
                        .child("NOT"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child("Network Optimization Tool"),
                ),
        )
        // Right: Status controls + Native Windows caption controls
        .child(
            div()
                .flex()
                .items_center()
                .h_full()
                .gap_2()
                // Dry-Run quick pill
                .child(
                    div()
                        .id("titlebar-dry-run")
                        .cursor_pointer()
                        .on_click(move |_, _, cx| {
                            store_dry.update(cx, |s, cx| s.toggle_dry_run(cx));
                        })
                        .child(badge(
                            if dry_run { "DRY-RUN" } else { "LIVE MODE" },
                            if dry_run {
                                BadgeTone::Warning
                            } else {
                                BadgeTone::Accent
                            },
                            &theme,
                        )),
                )
                // Privilege pill (or 1-click UAC elevation trigger)
                .child(if is_admin {
                    div()
                        .id("titlebar-priv-admin")
                        .child(
                            badge("Administrator", BadgeTone::Success, &theme)
                                .child(icon("icons/shield.svg", 11.0, theme.success)),
                        )
                        .into_any_element()
                } else {
                    div()
                        .id("titlebar-priv-elevate")
                        .cursor_pointer()
                        .on_click(move |_, window, cx| {
                            store_elevate.update(cx, |s, cx| s.request_elevation(window, cx));
                        })
                        .child(
                            badge("Elevate (UAC)", BadgeTone::Warning, &theme)
                                .child(icon("icons/shield_alert.svg", 11.0, theme.warning)),
                        )
                        .into_any_element()
                })
                // Refresh telemetry icon button
                .child(
                    div()
                        .id("titlebar-refresh")
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(28.0))
                        .rounded_md()
                        .cursor_pointer()
                        .hover(|s| s.bg(theme.surface_hover))
                        .on_click(move |_, _, cx| {
                            store_refresh.update(cx, |s, cx| s.refresh_telemetry(cx));
                        })
                        .child(if is_scanning {
                            spinning_icon("tb-spin", "icons/refresh.svg", 14.0, theme.accent)
                                .into_any_element()
                        } else {
                            icon("icons/refresh.svg", 14.0, theme.text_secondary).into_any_element()
                        }),
                )
                // Catppuccin Color Palette picker icon button
                .child(
                    div()
                        .id("titlebar-palette")
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(28.0))
                        .rounded_md()
                        .cursor_pointer()
                        .when(palette_open, |el| {
                            el.bg(theme.accent_soft)
                                .border_1()
                                .border_color(theme.accent_border)
                        })
                        .hover(|s| s.bg(theme.surface_hover))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_palette_popover(cx);
                        }))
                        .child(icon(
                            "icons/palette.svg",
                            14.0,
                            if palette_open {
                                theme.accent
                            } else {
                                theme.text_secondary
                            },
                        )),
                )
                // Divider before OS caption buttons
                .child(div().w(px(1.0)).h(px(16.0)).bg(theme.border_subtle).mx_1())
                // Minimize
                .child(
                    div()
                        .id("win-min")
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(44.0))
                        .h_full()
                        .window_control_area(WindowControlArea::Min)
                        .hover(|s| s.bg(theme.surface_hover))
                        .on_click(|_, window, _| window.minimize_window())
                        .child(icon("icons/minimize.svg", 13.0, theme.text_secondary)),
                )
                // Maximize / Restore (triggers native Windows 11 Snap Layout!)
                .child(
                    div()
                        .id("win-max")
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(44.0))
                        .h_full()
                        .window_control_area(WindowControlArea::Max)
                        .hover(|s| s.bg(theme.surface_hover))
                        .on_click(|_, window, _| window.zoom_window())
                        .child(icon(
                            "icons/maximize.svg",
                            if is_maximized { 11.5 } else { 12.5 },
                            theme.text_secondary,
                        )),
                )
                // Close
                .child(
                    div()
                        .id("win-close")
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(44.0))
                        .h_full()
                        .window_control_area(WindowControlArea::Close)
                        .hover(|s| s.bg(theme.danger_hover).text_color(gpui::white()))
                        .on_click(|_, window, _| window.remove_window())
                        .child(icon("icons/x.svg", 14.0, theme.text_secondary)),
                ),
        )
}
