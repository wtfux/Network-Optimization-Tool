use crate::components::primitives::{BadgeTone, ButtonVariant, action_button, badge, icon};
use crate::components::scrollbar::{ScrollAreaState, vertical_scrollbar};
use crate::state::{ActiveModal, AppStore};
use crate::theme::AppTheme;
use gpui::{Context, Entity, IntoElement, div, prelude::*, px};
use netopt_core::TweakCompliance;

/// Full-window translucent scrim + elevated confirmation/report dialog.
pub fn render_modal_overlay(
    store_entity: &Entity<AppStore>,
    report_scroll: ScrollAreaState,
    cx: &mut Context<crate::shell::NetOptShell>,
) -> Option<impl IntoElement> {
    let theme = AppTheme::current(cx).clone();
    let store = store_entity.read(cx);
    let modal = store.modal.clone()?;
    let dry_run = store.dry_run;
    let selected_count = store.selected_tweaks.len();
    let pending_selected = store
        .tweaks
        .iter()
        .filter(|t| {
            store.selected_tweaks.contains(&t.id) && t.compliance == TweakCompliance::NeedsChange
        })
        .count();
    let adapter_label = store
        .adapter
        .primary_adapter
        .as_ref()
        .map(|a| {
            format!(
                "{} (Instance {})",
                a.description,
                a.registry_instance.as_deref().unwrap_or("N/A")
            )
        })
        .unwrap_or_else(|| "No active adapter detected".into());

    let store_dismiss_bg = store_entity.clone();
    let store_dismiss_btn = store_entity.clone();
    let store_confirm = store_entity.clone();

    let dialog = match modal {
        ActiveModal::ConfirmApply => div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(icon("icons/zap.svg", 18.0, theme.accent))
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(theme.text_primary)
                                    .child(if dry_run {
                                        "Simulate Optimization Plan"
                                    } else {
                                        "Apply Network Optimizations"
                                    }),
                            ),
                    )
                    .child(badge(
                        if dry_run { "DRY-RUN" } else { "LIVE HKLM WRITE" },
                        if dry_run {
                            BadgeTone::Warning
                        } else {
                            BadgeTone::Accent
                        },
                        &theme,
                    )),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(theme.text_secondary)
                    .child(format!(
                        "You are about to {} {selected_count} selected optimization tweak(s) ({pending_selected} currently non-optimal) targeting:",
                        if dry_run { "simulate" } else { "apply" }
                    )),
            )
            .child(
                div()
                    .p_3()
                    .rounded_lg()
                    .bg(theme.surface_elevated)
                    .border_1()
                    .border_color(theme.border)
                    .text_xs()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(theme.text_primary)
                    .child(adapter_label),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(theme.warning)
                    .child("Note: NIC driver class keys and Nagle overrides require a Windows reboot to take full effect. You can revert all changes at any time."),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap_2()
                    .pt_2()
                    .child(action_button(
                        "modal-cancel",
                        "Cancel",
                        None,
                        ButtonVariant::Secondary,
                        false,
                        &theme,
                        move |_, cx| {
                            store_dismiss_btn.update(cx, |s, cx| s.dismiss_modal(cx));
                        },
                    ))
                    .child(action_button(
                        "modal-confirm-apply",
                        if dry_run {
                            "Run Simulation"
                        } else {
                            "Confirm & Apply"
                        },
                        Some("icons/zap.svg"),
                        ButtonVariant::Primary,
                        false,
                        &theme,
                        move |_, cx| {
                            store_confirm.update(cx, |s, cx| s.execute_selected_plan(cx));
                        },
                    )),
            ),

        ActiveModal::ConfirmRevert => div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(icon("icons/rotate_ccw.svg", 18.0, theme.danger))
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(theme.text_primary)
                                    .child("Restore Windows Network Defaults"),
                            ),
                    )
                    .child(badge(
                        if dry_run { "DRY-RUN" } else { "FULL RESET" },
                        BadgeTone::Danger,
                        &theme,
                    )),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(theme.text_secondary)
                    .child("This restores NIC driver defaults (LSO, buffers, EEE, PnP), removes Nagle overrides across all interfaces, resets Global TCP Chimney/RSS/NetDMA, restores IPv6 priority, re-enables Bluetooth, and switches IPv4 + DNS back to automatic DHCP."),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap_2()
                    .pt_2()
                    .child(action_button(
                        "modal-cancel-revert",
                        "Cancel",
                        None,
                        ButtonVariant::Secondary,
                        false,
                        &theme,
                        move |_, cx| {
                            store_dismiss_btn.update(cx, |s, cx| s.dismiss_modal(cx));
                        },
                    ))
                    .child(action_button(
                        "modal-confirm-revert",
                        if dry_run {
                            "Simulate Revert"
                        } else {
                            "Restore All Defaults"
                        },
                        Some("icons/rotate_ccw.svg"),
                        ButtonVariant::Danger,
                        false,
                        &theme,
                        move |_, cx| {
                            store_confirm.update(cx, |s, cx| s.execute_revert_all(cx));
                        },
                    )),
            ),

        ActiveModal::ExecutionReport(report) => {
            let ok = report.succeeded_count();
            let fail = report.failed_count();
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_lg()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(theme.text_primary)
                                .child(format!("{} Report", report.operation.label())),
                        )
                        .child(badge(
                            format!("{ok} passed · {fail} failed"),
                            if fail == 0 {
                                BadgeTone::Success
                            } else {
                                BadgeTone::Warning
                            },
                            &theme,
                        )),
                )
                .child(
                    div()
                        .relative()
                        .w_full()
                        .child(
                            div()
                                .id("report-scroll")
                                .track_scroll(&report_scroll.handle)
                                .flex()
                                .flex_col()
                                .gap_1()
                                .max_h(px(300.0))
                                .overflow_y_scroll()
                                .p_2()
                                .pr_5()
                                .rounded_lg()
                                .bg(theme.surface_elevated)
                                .border_1()
                                .border_color(theme.border_subtle)
                                .children(report.results.iter().map(|row| {
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap_3()
                                        .px_2()
                                        .py(px(5.0))
                                        .rounded_md()
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_2()
                                                .child(icon(
                                                    if row.succeeded {
                                                        "icons/check.svg"
                                                    } else {
                                                        "icons/x.svg"
                                                    },
                                                    13.0,
                                                    if row.succeeded {
                                                        theme.success
                                                    } else {
                                                        theme.danger
                                                    },
                                                ))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(gpui::FontWeight::MEDIUM)
                                                        .text_color(theme.text_primary)
                                                        .child(row.label.clone()),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(theme.text_secondary)
                                                .child(row.message.clone()),
                                        )
                                })),
                        )
                        .child(vertical_scrollbar(report_scroll, &theme)),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_end()
                        .pt_1()
                        .child(action_button(
                            "modal-close-report",
                            "Done",
                            None,
                            ButtonVariant::Primary,
                            false,
                            &theme,
                            move |_, cx| {
                                store_dismiss_btn.update(cx, |s, cx| s.dismiss_modal(cx));
                            },
                        )),
                )
        }
    };

    Some(
        div()
            .id("modal-scrim")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.modal_scrim)
            .on_click(move |_, _, cx| {
                store_dismiss_bg.update(cx, |s, cx| s.dismiss_modal(cx));
            })
            .child(
                div()
                    .id("modal-card")
                    .w(px(540.0))
                    .p_5()
                    .rounded_xl()
                    .bg(theme.surface)
                    .border_1()
                    .border_color(theme.border)
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(dialog),
            ),
    )
}
