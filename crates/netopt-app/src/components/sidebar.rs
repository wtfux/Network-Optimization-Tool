use crate::components::primitives::{BadgeTone, badge, icon};
use crate::state::{AppStore, Route};
use crate::theme::AppTheme;
use gpui::{Context, Entity, IntoElement, div, prelude::*, px};
use netopt_core::AdapterType;

/// Enterprise navigation rail with live telemetry badges and active adapter footer.
pub fn render_sidebar(
    store_entity: &Entity<AppStore>,
    cx: &mut Context<crate::shell::NetOptShell>,
) -> impl IntoElement {
    let theme = AppTheme::current(cx).clone();
    let store = store_entity.read(cx);
    let current_route = store.route;
    let pending_count = store.summary.needs_change;
    let best_dns_ms = store.dns_summary.as_ref().and_then(|s| s.best_ms);
    let adapter_opt = store.adapter.primary_adapter.clone();
    let health = store.summary.health_score();

    div()
        .flex()
        .flex_col()
        .justify_between()
        .w(px(236.0))
        .h_full()
        .flex_none()
        .bg(theme.sidebar_bg)
        .border_r_1()
        .border_color(theme.border_subtle)
        .p_3()
        // Top navigation items
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .px_2()
                        .pb_2()
                        .text_xs()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.text_muted)
                        .child("WORKSPACE"),
                )
                .children(Route::ALL.iter().copied().map(|route| {
                    let active = route == current_route;
                    let store_nav = store_entity.clone();
                    let fg = if active {
                        theme.text_primary
                    } else {
                        theme.text_secondary
                    };
                    let icon_col = if active {
                        theme.accent
                    } else {
                        theme.text_muted
                    };

                    div()
                        .id(("nav", route as usize))
                        .relative()
                        .flex()
                        .items_center()
                        .justify_between()
                        .px_3()
                        .py(px(8.0))
                        .rounded_lg()
                        .cursor_pointer()
                        .when(active, |el| {
                            el.bg(theme.surface_elevated)
                                .border_1()
                                .border_color(theme.border)
                        })
                        .when(!active, |el| {
                            el.border_1()
                                .border_color(gpui::transparent_black())
                                .hover(|s| s.bg(theme.surface_hover))
                        })
                        .on_click(move |_, _, cx| {
                            store_nav.update(cx, |s, cx| s.navigate(route, cx));
                        })
                        // Active left accent bar
                        .when(active, |el| {
                            el.child(
                                div()
                                    .absolute()
                                    .left(px(2.0))
                                    .top(px(7.0))
                                    .bottom(px(7.0))
                                    .w(px(3.0))
                                    .rounded_full()
                                    .bg(theme.accent),
                            )
                        })
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(icon(route.icon(), 15.0, icon_col))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(if active {
                                            gpui::FontWeight::SEMIBOLD
                                        } else {
                                            gpui::FontWeight::MEDIUM
                                        })
                                        .text_color(fg)
                                        .child(route.label()),
                                ),
                        )
                        .child(match route {
                            Route::Optimizations if pending_count > 0 => {
                                badge(format!("{pending_count}"), BadgeTone::Warning, &theme)
                                    .into_any_element()
                            }
                            Route::DnsBench if best_dns_ms.is_some() => badge(
                                format!("{:.0}ms", best_dns_ms.unwrap_or_default()),
                                BadgeTone::Success,
                                &theme,
                            )
                            .into_any_element(),
                            _ => div()
                                .text_xs()
                                .text_color(theme.text_muted)
                                .child(route.shortcut())
                                .into_any_element(),
                        })
                })),
        )
        // Bottom live adapter telemetry card
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .p_3()
                .rounded_xl()
                .bg(theme.surface)
                .border_1()
                .border_color(theme.border)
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
                                    match adapter_opt.as_ref().map(|a| a.adapter_type) {
                                        Some(AdapterType::WiFi) => "icons/wifi.svg",
                                        _ => "icons/ethernet.svg",
                                    },
                                    14.0,
                                    theme.accent,
                                ))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(theme.text_primary)
                                        .child(
                                            adapter_opt
                                                .as_ref()
                                                .map(|a| a.network_name.clone())
                                                .unwrap_or_else(|| "No Active NIC".into()),
                                        ),
                                ),
                        )
                        .child(badge(
                            format!("{health}%"),
                            if health >= 80 {
                                BadgeTone::Success
                            } else {
                                BadgeTone::Accent
                            },
                            &theme,
                        )),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.text_secondary)
                        .truncate()
                        .child(
                            adapter_opt
                                .as_ref()
                                .map(|a| a.description.clone())
                                .unwrap_or_else(|| "Waiting for adapter scan...".into()),
                        ),
                )
                .when_some(adapter_opt, |el, a| {
                    el.child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .pt_1()
                            .border_t_1()
                            .border_color(theme.border_subtle)
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.text_muted)
                                    .child(a.ip.ipv4_address.unwrap_or_else(|| "—".into())),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.text_muted)
                                    .child(format!(
                                        "Class {}",
                                        a.registry_instance.as_deref().unwrap_or("—")
                                    )),
                            ),
                    )
                }),
        )
}
