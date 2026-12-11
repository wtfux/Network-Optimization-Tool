use crate::components::{
    BadgeTone, ButtonVariant, ScrollAreaState, action_button, badge, card, icon, section_header,
    vertical_scrollbar, with_vertical_scrollbar,
};
use crate::state::{ActiveModal, AppStore};
use crate::theme::AppTheme;
use gpui::{Context, Entity, IntoElement, div, prelude::*, px};

pub fn render_audit(
    store_entity: &Entity<AppStore>,
    scroll: ScrollAreaState,
    log_scroll: ScrollAreaState,
    cx: &mut Context<crate::shell::NetOptShell>,
) -> impl IntoElement {
    let theme = AppTheme::current(cx).clone();
    let store = store_entity.read(cx);
    let logs = store.audit_log.clone();
    let dry_run = store.dry_run;
    let is_applying = store.is_applying;

    let store_export = store_entity.clone();
    let store_revert = store_entity.clone();

    let content = div()
        .id("audit-scroll")
        .track_scroll(&scroll.handle)
        .flex()
        .flex_col()
        .flex_1()
        .w_full()
        .min_w_0()
        .h_full()
        .overflow_y_scroll()
        .p_6()
        .pr_7()
        .gap_4()
        .child(section_header(
            "Snapshots, Audit Ledger & Factory Rollback",
            "Export verifiable JSON state snapshots before changes and restore all Windows network defaults in one click.",
            &theme,
        ))
        // Stacked vertically: Export System Telemetry Snapshot above Restore All Windows Defaults
        .child(
            div()
                .flex()
                .flex_col()
                .w_full()
                .min_w_0()
                .gap_4()
                // Export Snapshot Card
                .child(
                    card(&theme)
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .w_full()
                                .min_w_0()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .min_w_0()
                                        .child(icon("icons/download.svg", 16.0, theme.accent))
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(theme.text_primary)
                                                .child("Export System Telemetry Snapshot"),
                                        ),
                                )
                                .child(badge("JSON BACKUP", BadgeTone::Accent, &theme)),
                        )
                        .child(
                            div()
                                .w_full()
                                .min_w_0()
                                .text_xs()
                                .text_color(theme.text_secondary)
                                .child("Writes a timestamped JSON artifact containing active NIC metadata, IPv4/DNS state, and every inspected HKLM registry value for compliance or diffing."),
                        )
                        .child(
                            div().flex().pt_1().child(action_button(
                                "audit-export-json",
                                "Export JSON Snapshot",
                                Some("icons/download.svg"),
                                ButtonVariant::Primary,
                                false,
                                &theme,
                                move |_, cx| {
                                    store_export.update(cx, |s, cx| s.export_snapshot_json(cx));
                                },
                            )),
                        ),
                )
                // Full Revert Card (placed below Export System Telemetry Snapshot)
                .child(
                    card(&theme)
                        .gap_3()
                        .border_color(theme.danger_border)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .w_full()
                                .min_w_0()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .min_w_0()
                                        .child(icon("icons/rotate_ccw.svg", 16.0, theme.danger))
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(theme.text_primary)
                                                .child("Restore All Windows Defaults"),
                                        ),
                                )
                                .child(badge("FULL ROLLBACK", BadgeTone::Danger, &theme)),
                        )
                        .child(
                            div()
                                .w_full()
                                .min_w_0()
                                .text_xs()
                                .text_color(theme.text_secondary)
                                .child("Reverts NIC driver keys (LSO, buffers, EEE, PnP), deletes Nagle overrides, resets Global TCP Chimney/RSS/NetDMA, restores IPv6, re-enables Bluetooth, and returns IPv4 & DNS to DHCP."),
                        )
                        .child(
                            div().flex().pt_1().child(action_button(
                                "audit-revert-all",
                                if dry_run {
                                    "Simulate Full Revert"
                                } else {
                                    "Revert All Optimizations"
                                },
                                Some("icons/rotate_ccw.svg"),
                                ButtonVariant::Danger,
                                is_applying,
                                &theme,
                                move |_, cx| {
                                    store_revert.update(cx, |s, cx| {
                                        s.open_modal(ActiveModal::ConfirmRevert, cx);
                                    });
                                },
                            )),
                        ),
                ),
        )
        // Chronological Audit Ledger
        .child(
            card(&theme)
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .w_full()
                        .min_w_0()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(theme.text_primary)
                                .child("Session Audit Log"),
                        )
                        .child(badge(
                            format!("{} event(s)", logs.len()),
                            BadgeTone::Neutral,
                            &theme,
                        )),
                )
                .child(if logs.is_empty() {
                    div()
                        .py_6()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child("No operations recorded yet in this session.")
                        .into_any_element()
                } else {
                    div()
                        .relative()
                        .w_full()
                        .min_w_0()
                        .child(
                            div()
                                .id("audit-log-subscroll")
                                .track_scroll(&log_scroll.handle)
                                .flex()
                                .flex_col()
                                .w_full()
                                .min_w_0()
                                .gap_2()
                                .max_h(px(260.0))
                                .overflow_y_scroll()
                                .pr_4()
                                .children(logs.into_iter().enumerate().map(|(i, entry)| {
                                    div()
                                        .id(("audit-row", i))
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .w_full()
                                        .min_w_0()
                                        .gap_3()
                                        .px_3()
                                        .py(px(10.0))
                                        .rounded_lg()
                                        .bg(theme.surface_elevated)
                                        .border_1()
                                        .border_color(theme.border_subtle)
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .flex_1()
                                                .min_w_0()
                                                .gap_3()
                                                .child(badge(
                                                    entry.operation.label(),
                                                    if entry.succeeded {
                                                        BadgeTone::Accent
                                                    } else {
                                                        BadgeTone::Danger
                                                    },
                                                    &theme,
                                                ))
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .truncate()
                                                        .text_xs()
                                                        .font_weight(gpui::FontWeight::MEDIUM)
                                                        .text_color(theme.text_primary)
                                                        .child(entry.summary),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex_none()
                                                .text_xs()
                                                .text_color(theme.text_muted)
                                                .child(
                                                    entry.timestamp.format("%H:%M:%S UTC").to_string(),
                                                ),
                                        )
                                })),
                        )
                        .child(vertical_scrollbar(log_scroll, &theme))
                        .into_any_element()
                }),
        );

    with_vertical_scrollbar(content, scroll, &theme)
}
