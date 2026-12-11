use crate::components::{
    BadgeTone, ButtonVariant, ScrollAreaState, action_button, badge, card, health_gauge, icon,
    progress_bar, section_header, stat_tile, with_vertical_scrollbar,
};
use crate::state::{ActiveModal, AppStore, Route};
use crate::theme::AppTheme;
use gpui::{Context, Entity, IntoElement, div, prelude::*, px};
use netopt_core::{AdapterType, OptimizationCategory, TweakCompliance};

pub fn render_dashboard(
    store_entity: &Entity<AppStore>,
    scroll: ScrollAreaState,
    cx: &mut Context<crate::shell::NetOptShell>,
) -> impl IntoElement {
    let theme = AppTheme::current(cx).clone();
    let store = store_entity.read(cx);
    let summary = store.summary;
    let score = summary.health_score();
    let adapter = store.adapter.primary_adapter.clone();
    let bluetooth = store.adapter.bluetooth;
    let tweaks = store.tweaks.clone();
    let is_scanning = store.is_scanning;
    let dry_run = store.dry_run;
    let reboot_required = store.reboot_required;
    let best_dns = store.dns_summary.clone();

    let store_apply = store_entity.clone();
    let store_bench = store_entity.clone();
    let store_scan = store_entity.clone();
    let store_opts = store_entity.clone();

    let content = div()
        .id("dashboard-scroll")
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
        .gap_5()
        // Optional reboot notice banner
        .when(reboot_required, |el| {
            el.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_4()
                    .py_3()
                    .rounded_xl()
                    .bg(theme.warning_soft)
                    .border_1()
                    .border_color(theme.warning_border)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(icon("icons/shield_alert.svg", 16.0, theme.warning))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(theme.text_primary)
                                    .child("Reboot required for NIC driver & TCP registry updates to take full effect."),
                            ),
                    )
                    .child(badge("PENDING REBOOT", BadgeTone::Warning, &theme)),
            )
        })
        // Top Header + Primary Quick Actions
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_4()
                .child(section_header(
                    "Network Telemetry Overview",
                    "Live Windows NIC driver, TCP/IP stack, Nagle, and DNS readiness posture.",
                    &theme,
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(action_button(
                            "dash-rescan",
                            if is_scanning { "Scanning..." } else { "Rescan" },
                            Some("icons/refresh.svg"),
                            ButtonVariant::Secondary,
                            is_scanning,
                            &theme,
                            move |_, cx| {
                                store_scan.update(cx, |s, cx| s.refresh_telemetry(cx));
                            },
                        ))
                        .child(action_button(
                            "dash-dns-bench",
                            "DNS Speed Test",
                            Some("icons/globe.svg"),
                            ButtonVariant::Secondary,
                            false,
                            &theme,
                            move |_, cx| {
                                store_bench.update(cx, |s, cx| {
                                    s.navigate(Route::DnsBench, cx);
                                    if s.dns_summary.is_none() && !s.is_benchmarking {
                                        s.run_dns_benchmark(cx);
                                    }
                                });
                            },
                        ))
                        .child(action_button(
                            "dash-apply",
                            if dry_run {
                                "Simulate Plan"
                            } else {
                                "Apply Optimizations"
                            },
                            Some("icons/zap.svg"),
                            ButtonVariant::Primary,
                            false,
                            &theme,
                            move |_, cx| {
                                store_apply.update(cx, |s, cx| {
                                    s.open_modal(ActiveModal::ConfirmApply, cx);
                                });
                            },
                        )),
                ),
        )
        // Row 1: Hero Health Gauge Card + Active Physical Adapter Card
        .child(
            div()
                .flex()
                .gap_4()
                // Hero compliance card
                .child(
                    card(&theme)
                        .flex_1()
                        .gap_4()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(theme.text_primary)
                                        .child("Optimization Posture"),
                                )
                                .child(badge(
                                    if score >= 85 {
                                        "Production Tuned"
                                    } else if score >= 50 {
                                        "Partially Tuned"
                                    } else {
                                        "Default / Untuned"
                                    },
                                    if score >= 85 {
                                        BadgeTone::Success
                                    } else if score >= 50 {
                                        BadgeTone::Accent
                                    } else {
                                        BadgeTone::Warning
                                    },
                                    &theme,
                                )),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_5()
                                .child(health_gauge(score, &theme))
                                .child(
                                    div()
                                        .flex()
                                        .flex_1()
                                        .gap_3()
                                        .child(stat_tile(
                                            "OPTIMAL",
                                            format!("{}", summary.optimal),
                                            "Matching target",
                                            theme.success,
                                            &theme,
                                        ))
                                        .child(stat_tile(
                                            "PENDING",
                                            format!("{}", summary.needs_change),
                                            "Ready to tune",
                                            theme.warning,
                                            &theme,
                                        ))
                                        .child(stat_tile(
                                            "FASTEST DNS",
                                            best_dns
                                                .as_ref()
                                                .and_then(|b| b.best_ms)
                                                .map(|ms| format!("{ms:.1} ms"))
                                                .unwrap_or_else(|| "—".into()),
                                            best_dns
                                                .as_ref()
                                                .and_then(|b| b.best_name.clone())
                                                .unwrap_or_else(|| "Not benchmarked".into()),
                                            theme.accent,
                                            &theme,
                                        )),
                                ),
                        ),
                )
                // Active Physical Adapter Card
                .child(
                    card(&theme)
                        .w(px(360.0))
                        .flex_none()
                        .gap_3()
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
                                        .child(icon(
                                            match adapter.as_ref().map(|a| a.adapter_type) {
                                                Some(AdapterType::WiFi) => "icons/wifi.svg",
                                                _ => "icons/ethernet.svg",
                                            },
                                            15.0,
                                            theme.accent,
                                        ))
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(theme.text_primary)
                                                .child("Active Physical NIC"),
                                        ),
                                )
                                .child(badge(
                                    adapter
                                        .as_ref()
                                        .map(|a| a.adapter_type.label())
                                        .unwrap_or("Offline"),
                                    if adapter.is_some() {
                                        BadgeTone::Accent
                                    } else {
                                        BadgeTone::Danger
                                    },
                                    &theme,
                                )),
                        )
                        .child(match adapter {
                            Some(nic) => div()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(theme.text_primary)
                                        .child(nic.description),
                                )
                                .child(kv_row("Network / SSID", &nic.network_name, &theme))
                                .child(kv_row(
                                    "IPv4 Address",
                                    &format!(
                                        "{} ({})",
                                        nic.ip.ipv4_address.as_deref().unwrap_or("—"),
                                        if nic.ip.is_static { "Static" } else { "DHCP" }
                                    ),
                                    &theme,
                                ))
                                .child(kv_row(
                                    "Gateway",
                                    nic.ip.gateway.as_deref().unwrap_or("—"),
                                    &theme,
                                ))
                                .child(kv_row(
                                    "Active DNS",
                                    &format_dns(
                                        nic.ip.primary_dns.as_deref(),
                                        nic.ip.secondary_dns.as_deref(),
                                    ),
                                    &theme,
                                ))
                                .child(kv_row(
                                    "Registry Class",
                                    nic.registry_instance.as_deref().unwrap_or("Not Resolved"),
                                    &theme,
                                ))
                                .child(kv_row("Bluetooth Radio", bluetooth.label(), &theme))
                                .into_any_element(),
                            None => div()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .py_4()
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(theme.text_secondary)
                                        .child("No active physical Ethernet or Wi-Fi adapter detected."),
                                )
                                .into_any_element(),
                        }),
                ),
        )
        // Row 2: Subsystem Category Compliance Matrix
        .child(
            card(&theme)
                .gap_4()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(section_header(
                            "Subsystem Compliance Matrix",
                            "Click any subsystem to inspect registry values and toggle individual tweaks.",
                            &theme,
                        ))
                        .child(action_button(
                            "dash-open-matrix",
                            "Open Full Matrix",
                            Some("icons/sliders.svg"),
                            ButtonVariant::Ghost,
                            false,
                            &theme,
                            move |_, cx| {
                                store_opts.update(cx, |s, cx| {
                                    s.set_category_filter(None, cx);
                                    s.navigate(Route::Optimizations, cx);
                                });
                            },
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_3()
                        .children(OptimizationCategory::ALL.iter().copied().map(|cat| {
                            let cat_tweaks: Vec<_> =
                                tweaks.iter().filter(|t| t.category == cat).collect();
                            let optimal = cat_tweaks
                                .iter()
                                .filter(|t| t.compliance == TweakCompliance::Optimal)
                                .count();
                            let applicable = cat_tweaks
                                .iter()
                                .filter(|t| t.compliance != TweakCompliance::NotApplicable)
                                .count();
                            let ratio = if applicable == 0 {
                                1.0
                            } else {
                                optimal as f32 / applicable as f32
                            };
                            let bar_col = if ratio >= 0.99 {
                                theme.success
                            } else if ratio >= 0.5 {
                                theme.accent
                            } else {
                                theme.warning
                            };
                            let store_cat = store_entity.clone();

                            div()
                                .id(("cat-card", cat as usize))
                                .flex()
                                .flex_col()
                                .gap_2()
                                .w(px(275.0))
                                .p_3()
                                .rounded_xl()
                                .bg(theme.surface_elevated)
                                .border_1()
                                .border_color(theme.border_subtle)
                                .cursor_pointer()
                                .hover(|s| s.bg(theme.surface_hover).border_color(theme.border))
                                .on_click(move |_, _, cx| {
                                    store_cat.update(cx, |s, cx| s.jump_to_category(cat, cx));
                                })
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(theme.text_primary)
                                                .child(cat.label()),
                                        )
                                        .child(badge(
                                            format!("{optimal}/{applicable}"),
                                            if optimal == applicable {
                                                BadgeTone::Success
                                            } else {
                                                BadgeTone::Warning
                                            },
                                            &theme,
                                        )),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.text_secondary)
                                        .child(cat.description()),
                                )
                                .child(progress_bar(ratio, bar_col, 5.0, &theme))
                        })),
                ),
        );

    with_vertical_scrollbar(content, scroll, &theme)
}

fn kv_row(label: &str, value: &str, theme: &AppTheme) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .text_xs()
        .child(div().text_color(theme.text_muted).child(label.to_string()))
        .child(
            div()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(theme.text_primary)
                .child(value.to_string()),
        )
}

fn format_dns(primary: Option<&str>, secondary: Option<&str>) -> String {
    match (primary, secondary) {
        (Some(p), Some(s)) => format!("{p}, {s}"),
        (Some(p), None) => p.to_string(),
        _ => "Automatic (DHCP)".to_string(),
    }
}
