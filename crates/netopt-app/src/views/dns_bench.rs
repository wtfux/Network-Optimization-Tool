use crate::components::{
    BadgeTone, ButtonVariant, ScrollAreaState, action_button, badge, card, icon, progress_bar,
    section_header, stat_tile, with_vertical_scrollbar,
};
use crate::state::AppStore;
use crate::theme::AppTheme;
use gpui::{Context, Entity, IntoElement, div, prelude::*, px};
use netopt_core::LatencyTier;

pub fn render_dns_bench(
    store_entity: &Entity<AppStore>,
    scroll: ScrollAreaState,
    cx: &mut Context<crate::shell::NetOptShell>,
) -> impl IntoElement {
    let theme = AppTheme::current(cx).clone();
    let store = store_entity.read(cx);
    let is_bench = store.is_benchmarking;
    let total = store.dns_total.max(1);
    let completed = store.dns_completed;
    let results = store.dns_results.clone();
    let summary = store.dns_summary.clone();
    let dry_run = store.dry_run;
    let current_dns = store
        .adapter
        .primary_adapter
        .as_ref()
        .and_then(|a| a.ip.primary_dns.clone())
        .unwrap_or_else(|| "Automatic (DHCP)".into());

    let store_run = store_entity.clone();
    let max_latency = results
        .iter()
        .filter_map(|r| r.avg_ms)
        .fold(50.0_f32, f32::max)
        .max(25.0);

    let content = div()
        .id("dns-scroll")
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
        // Header + Run Benchmark CTA
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_4()
                .child(section_header(
                    "Parallel Gaming DNS Benchmark",
                    "Probes all 20 top public DNS resolvers concurrently via native Win32 ICMP Echo (3 samples each).",
                    &theme,
                ))
                .child(action_button(
                    "dns-run-btn",
                    if is_bench {
                        format!("Probing {completed}/{total}...")
                    } else {
                        "Run 20-Server Benchmark".into()
                    },
                    Some("icons/play.svg"),
                    ButtonVariant::Primary,
                    is_bench,
                    &theme,
                    move |_, cx| {
                        store_run.update(cx, |s, cx| s.run_dns_benchmark(cx));
                    },
                )),
        )
        // Live progress bar during scan
        .when(is_bench, |el| {
            let ratio = completed as f32 / total as f32;
            el.child(
                card(&theme)
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .child(
                                div()
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(theme.text_primary)
                                    .child("Measuring concurrent ICMP round-trip times & jitter..."),
                            )
                            .child(
                                div()
                                    .text_color(theme.accent)
                                    .child(format!("{completed} / {total} completed")),
                            ),
                    )
                    .child(progress_bar(ratio, theme.accent, 6.0, &theme)),
            )
        })
        // Fastest Resolver Spotlight Card
        .child(
            card(&theme)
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
                                .child(icon("icons/activity.svg", 16.0, theme.accent))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(theme.text_primary)
                                        .child("Benchmark Spotlight"),
                                ),
                        )
                        .when_some(
                            summary.as_ref().and_then(|s| s.results.first()).cloned(),
                            |el, best| {
                                let store_apply_best = store_entity.clone();
                                let name = best.provider_name.clone();
                                let ip = best.ip.clone();
                                let sec = best.secondary_ip.clone();
                                el.child(action_button(
                                    "dns-apply-fastest",
                                    if dry_run {
                                        format!("Simulate Fastest ({})", best.ip)
                                    } else {
                                        format!("Apply Fastest ({})", best.ip)
                                    },
                                    Some("icons/zap.svg"),
                                    ButtonVariant::Success,
                                    best.avg_ms.is_none(),
                                    &theme,
                                    move |_, cx| {
                                        store_apply_best.update(cx, |s, cx| {
                                            s.apply_dns_resolver(
                                                name.clone(),
                                                ip.clone(),
                                                sec.clone(),
                                                cx,
                                            );
                                        });
                                    },
                                ))
                            },
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap_3()
                        .child(stat_tile(
                            "FASTEST RESOLVER",
                            summary
                                .as_ref()
                                .and_then(|s| s.best_name.clone())
                                .unwrap_or_else(|| "Not Tested".into()),
                            summary
                                .as_ref()
                                .and_then(|s| s.best_ip.clone())
                                .unwrap_or_else(|| "Click Run Benchmark".into()),
                            theme.success,
                            &theme,
                        ))
                        .child(stat_tile(
                            "LOWEST LATENCY",
                            summary
                                .as_ref()
                                .and_then(|s| s.best_ms)
                                .map(|ms| format!("{ms:.1} ms"))
                                .unwrap_or_else(|| "—".into()),
                            summary
                                .as_ref()
                                .map(|s| format!("Finished in {:.2}s", s.duration_ms as f32 / 1000.0))
                                .unwrap_or_else(|| "Parallel Win32 ICMP".into()),
                            theme.accent,
                            &theme,
                        ))
                        .child(stat_tile(
                            "CURRENT ACTIVE DNS",
                            current_dns,
                            "Primary IPv4 resolver on NIC",
                            theme.text_primary,
                            &theme,
                        )),
                ),
        )
        // Ranked Results Table
        .child(
            card(&theme)
                .gap_3()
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
                                .child(format!("Resolver Leaderboard ({} results)", results.len())),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(badge("< 25 ms", BadgeTone::Success, &theme))
                                .child(badge("25–50 ms", BadgeTone::Warning, &theme))
                                .child(badge("50+ ms / Timeout", BadgeTone::Danger, &theme)),
                        ),
                )
                .child(if results.is_empty() && !is_bench {
                    div()
                        .py_8()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .child(icon("icons/globe.svg", 28.0, theme.text_muted))
                        .child(
                            div()
                                .text_sm()
                                .text_color(theme.text_secondary)
                                .child("No benchmark results yet. Launch a 20-server parallel probe to rank resolvers for your connection."),
                        )
                        .into_any_element()
                } else {
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .children(results.into_iter().enumerate().map(|(rank, row)| {
                            let (bar_color, tone) = match row.tier {
                                LatencyTier::Excellent => (theme.success, BadgeTone::Success),
                                LatencyTier::Good => (theme.warning, BadgeTone::Warning),
                                LatencyTier::High | LatencyTier::Timeout => {
                                    (theme.danger, BadgeTone::Danger)
                                }
                            };
                            let bar_fraction = row
                                .avg_ms
                                .map(|ms| (ms / max_latency).clamp(0.06, 1.0))
                                .unwrap_or(0.0);

                            let store_apply_row = store_entity.clone();
                            let p_name = row.provider_name.clone();
                            let p_ip = row.ip.clone();
                            let p_sec = row.secondary_ip.clone();

                            div()
                                .id(("dns-row", rank))
                                .flex()
                                .items_center()
                                .gap_4()
                                .px_3()
                                .py(px(9.0))
                                .rounded_lg()
                                .bg(theme.surface_elevated)
                                .border_1()
                                .border_color(if rank == 0 && row.avg_ms.is_some() {
                                    theme.success_border
                                } else {
                                    theme.border_subtle
                                })
                                // Rank #
                                .child(
                                    div()
                                        .w(px(28.0))
                                        .text_xs()
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(if rank == 0 {
                                            theme.success
                                        } else {
                                            theme.text_muted
                                        })
                                        .child(format!("#{}", rank + 1)),
                                )
                                // Provider & IP
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .w(px(195.0))
                                        .flex_none()
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(theme.text_primary)
                                                .child(row.provider_name),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(theme.text_muted)
                                                .child(format!("{} · {}", row.ip, row.privacy_tag)),
                                        ),
                                )
                                // Visual Latency Meter
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .flex_1()
                                        .gap_1()
                                        .child(progress_bar(bar_fraction, bar_color, 7.0, &theme))
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .justify_between()
                                                .text_xs()
                                                .text_color(theme.text_muted)
                                                .child(match (row.min_ms, row.max_ms) {
                                                    (Some(min), Some(max)) => {
                                                        format!("min {min:.1} ms · max {max:.1} ms")
                                                    }
                                                    _ => "No ICMP reply".into(),
                                                })
                                                .child(
                                                    row.jitter_ms
                                                        .map(|j| format!("jitter {j:.1} ms"))
                                                        .unwrap_or_else(|| "100% loss".into()),
                                                ),
                                        ),
                                )
                                // Avg latency badge
                                .child(
                                    div().w(px(86.0)).flex().justify_end().child(badge(
                                        row.avg_ms
                                            .map(|ms| format!("{ms:.1} ms"))
                                            .unwrap_or_else(|| "Timeout".into()),
                                        tone,
                                        &theme,
                                    )),
                                )
                                // 1-Click Apply button
                                .child(action_button(
                                    ("dns-apply", rank),
                                    "Use",
                                    None,
                                    ButtonVariant::Secondary,
                                    row.avg_ms.is_none(),
                                    &theme,
                                    move |_, cx| {
                                        store_apply_row.update(cx, |s, cx| {
                                            s.apply_dns_resolver(
                                                p_name.clone(),
                                                p_ip.clone(),
                                                p_sec.clone(),
                                                cx,
                                            );
                                        });
                                    },
                                ))
                        }))
                        .into_any_element()
                }),
        );

    with_vertical_scrollbar(content, scroll, &theme)
}
