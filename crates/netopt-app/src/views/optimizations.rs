use crate::components::{
    BadgeTone, ButtonVariant, ScrollAreaState, action_button, badge, card, icon, section_header,
    toggle_switch, with_vertical_scrollbar,
};
use crate::state::{ActiveModal, AppStore};
use crate::theme::AppTheme;
use gpui::{Context, Entity, IntoElement, div, prelude::*, px};
use netopt_core::{OptimizationCategory, PresetKind, TweakCompliance, built_in_profiles};

pub fn render_optimizations(
    store_entity: &Entity<AppStore>,
    scroll: ScrollAreaState,
    cx: &mut Context<crate::shell::NetOptShell>,
) -> impl IntoElement {
    let theme = AppTheme::current(cx).clone();
    let store = store_entity.read(cx);
    let tweaks = store.tweaks.clone();
    let selected = store.selected_tweaks.clone();
    let active_preset = store.active_preset;
    let category_filter = store.category_filter;
    let only_pending = store.only_pending_filter;
    let dry_run = store.dry_run;
    let is_applying = store.is_applying;

    let visible_tweaks: Vec<_> = tweaks
        .iter()
        .filter(|t| category_filter.is_none_or(|c| t.category == c))
        .filter(|t| !only_pending || t.compliance == TweakCompliance::NeedsChange)
        .cloned()
        .collect();

    let selected_pending = tweaks
        .iter()
        .filter(|t| selected.contains(&t.id) && t.compliance == TweakCompliance::NeedsChange)
        .count();

    let store_pending_only = store_entity.clone();
    let store_sel_pending = store_entity.clone();
    let store_clear = store_entity.clone();
    let store_apply = store_entity.clone();
    let store_revert = store_entity.clone();
    let store_all_cat = store_entity.clone();

    div()
        .flex()
        .flex_col()
        .flex_1()
        .h_full()
        // Main scrollable matrix body
        .child(with_vertical_scrollbar(
            div()
                .id("opt-scroll")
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
                // Header + Preset selector strip
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_4()
                        .child(section_header(
                            "Optimization Matrix",
                            "Inspect live HKLM registry & TCP stack parameters, choose a preset, or curate individual tweaks.",
                            &theme,
                        ))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .children(built_in_profiles().into_iter().map(|profile| {
                                    let is_active = profile.kind == active_preset;
                                    let kind = profile.kind;
                                    let store_p = store_entity.clone();
                                    action_button(
                                        ("preset", kind as usize),
                                        profile.kind.label(),
                                        None,
                                        if is_active {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Secondary
                                        },
                                        false,
                                        &theme,
                                        move |_, cx| {
                                            store_p.update(cx, |s, cx| s.apply_preset(kind, cx));
                                        },
                                    )
                                })),
                        ),
                )
                // Filter bar: Category pills + Pending-Only toggle + Bulk select
                .child(
                    card(&theme)
                        .p_3()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .flex_wrap()
                                .gap_2()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .flex_wrap()
                                        .gap_1()
                                        .child(category_chip(
                                            "cat-all",
                                            "All Subsystems",
                                            category_filter.is_none(),
                                            &theme,
                                            move |_, cx| {
                                                store_all_cat.update(cx, |s, cx| {
                                                    s.set_category_filter(None, cx);
                                                });
                                            },
                                        ))
                                        .children(OptimizationCategory::ALL.iter().copied().map(
                                            |cat| {
                                                let active = category_filter == Some(cat);
                                                let store_c = store_entity.clone();
                                                category_chip(
                                                    ("cat-chip", cat as usize),
                                                    cat.short_label(),
                                                    active,
                                                    &theme,
                                                    move |_, cx| {
                                                        store_c.update(cx, |s, cx| {
                                                            s.set_category_filter(Some(cat), cx);
                                                        });
                                                    },
                                                )
                                            },
                                        )),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_3()
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(theme.text_secondary)
                                                        .child("Pending only"),
                                                )
                                                .child(toggle_switch(
                                                    "filter-pending",
                                                    only_pending,
                                                    &theme,
                                                    move |_, cx| {
                                                        store_pending_only.update(cx, |s, cx| {
                                                            s.toggle_only_pending(cx);
                                                        });
                                                    },
                                                )),
                                        )
                                        .child(action_button(
                                            "sel-pending",
                                            "Select Pending",
                                            None,
                                            ButtonVariant::Ghost,
                                            false,
                                            &theme,
                                            move |_, cx| {
                                                store_sel_pending
                                                    .update(cx, |s, cx| s.select_all_pending(cx));
                                            },
                                        ))
                                        .child(action_button(
                                            "sel-clear",
                                            "Clear",
                                            None,
                                            ButtonVariant::Ghost,
                                            false,
                                            &theme,
                                            move |_, cx| {
                                                store_clear
                                                    .update(cx, |s, cx| s.clear_selection(cx));
                                            },
                                        )),
                                ),
                        ),
                )
                // Tweak rows list
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .children(visible_tweaks.into_iter().map(|tweak| {
                            let is_checked = selected.contains(&tweak.id);
                            let id = tweak.id;
                            let store_toggle = store_entity.clone();
                            let status_tone = match tweak.compliance {
                                TweakCompliance::Optimal => BadgeTone::Success,
                                TweakCompliance::NeedsChange => BadgeTone::Warning,
                                TweakCompliance::NotApplicable => BadgeTone::Neutral,
                            };

                            div()
                                .id(("tweak-row", id as usize))
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_4()
                                .px_4()
                                .py_3()
                                .rounded_xl()
                                .bg(theme.surface)
                                .border_1()
                                .border_color(if is_checked {
                                    theme.accent_border
                                } else {
                                    theme.border
                                })
                                .hover(|s| s.bg(theme.surface_elevated))
                                // Left: Toggle + Title + Description + Registry Path
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_3()
                                        .flex_1()
                                        .child(toggle_switch(
                                            ("tweak-sw", id as usize),
                                            is_checked,
                                            &theme,
                                            move |_, cx| {
                                                store_toggle
                                                    .update(cx, |s, cx| s.toggle_tweak(id, cx));
                                            },
                                        ))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .gap(px(2.0))
                                                .flex_1()
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .gap_2()
                                                        .child(
                                                            div()
                                                                .text_sm()
                                                                .font_weight(
                                                                    gpui::FontWeight::SEMIBOLD,
                                                                )
                                                                .text_color(theme.text_primary)
                                                                .child(tweak.name),
                                                        )
                                                        .child(badge(
                                                            tweak.category.short_label(),
                                                            BadgeTone::Neutral,
                                                            &theme,
                                                        ))
                                                        .when(tweak.requires_reboot, |el| {
                                                            el.child(badge(
                                                                "Reboot",
                                                                BadgeTone::Neutral,
                                                                &theme,
                                                            ))
                                                        }),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(theme.text_secondary)
                                                        .child(tweak.impact_summary),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(theme.text_muted)
                                                        .child(tweak.mechanism),
                                                ),
                                        ),
                                )
                                // Right: Live Diff (`Current -> Target`) + Compliance Badge
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_3()
                                        .flex_none()
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_2()
                                                .px_3()
                                                .py(px(5.0))
                                                .rounded_lg()
                                                .bg(theme.surface_elevated)
                                                .border_1()
                                                .border_color(theme.border_subtle)
                                                .text_xs()
                                                .child(
                                                    div()
                                                        .text_color(match tweak.compliance {
                                                            TweakCompliance::Optimal => {
                                                                theme.success
                                                            }
                                                            TweakCompliance::NeedsChange => {
                                                                theme.warning
                                                            }
                                                            TweakCompliance::NotApplicable => {
                                                                theme.text_muted
                                                            }
                                                        })
                                                        .child(tweak.current_value),
                                                )
                                                .child(
                                                    div()
                                                        .text_color(theme.text_muted)
                                                        .child("->"),
                                                )
                                                .child(
                                                    div()
                                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                                        .text_color(theme.accent)
                                                        .child(tweak.target_value),
                                                ),
                                        )
                                        .child(badge(
                                            tweak.compliance.label(),
                                            status_tone,
                                            &theme,
                                        )),
                                )
                        })),
                ),
            scroll,
            &theme,
        ))
        // Sticky bottom transaction bar
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px_6()
                .py_3()
                .bg(theme.titlebar_bg)
                .border_t_1()
                .border_color(theme.border)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(icon("icons/sliders.svg", 15.0, theme.accent))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(theme.text_primary)
                                .child(format!(
                                    "{} tweak(s) selected · {} pending change(s)",
                                    selected.len(),
                                    selected_pending
                                )),
                        )
                        .child(badge(
                            if active_preset == PresetKind::Custom {
                                "Custom"
                            } else {
                                active_preset.label()
                            },
                            BadgeTone::Accent,
                            &theme,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(action_button(
                            "opt-revert-all",
                            "Revert All Defaults",
                            Some("icons/rotate_ccw.svg"),
                            ButtonVariant::Danger,
                            is_applying,
                            &theme,
                            move |_, cx| {
                                store_revert.update(cx, |s, cx| {
                                    s.open_modal(ActiveModal::ConfirmRevert, cx);
                                });
                            },
                        ))
                        .child(action_button(
                            "opt-apply-selected",
                            if is_applying {
                                "Working..."
                            } else if dry_run {
                                "Simulate Selected"
                            } else {
                                "Apply Selected"
                            },
                            Some("icons/zap.svg"),
                            ButtonVariant::Primary,
                            is_applying || selected.is_empty(),
                            &theme,
                            move |_, cx| {
                                store_apply.update(cx, |s, cx| {
                                    s.open_modal(ActiveModal::ConfirmApply, cx);
                                });
                            },
                        )),
                ),
        )
}

fn category_chip(
    id: impl Into<gpui::ElementId>,
    label: &str,
    active: bool,
    theme: &AppTheme,
    on_click: impl Fn(&mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px_3()
        .py(px(5.0))
        .rounded_lg()
        .cursor_pointer()
        .text_xs()
        .font_weight(if active {
            gpui::FontWeight::SEMIBOLD
        } else {
            gpui::FontWeight::MEDIUM
        })
        .bg(if active {
            theme.accent_soft
        } else {
            gpui::transparent_black()
        })
        .border_1()
        .border_color(if active {
            theme.accent_border
        } else {
            theme.border_subtle
        })
        .text_color(if active {
            theme.accent
        } else {
            theme.text_secondary
        })
        .hover(|s| s.bg(theme.surface_hover))
        .on_click(move |_, window, cx| on_click(window, cx))
        .child(label.to_string())
}
