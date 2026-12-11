use crate::theme::AppTheme;
use gpui::{
    Animation, AnimationExt as _, App, Div, ElementId, Hsla, IntoElement, SharedString,
    Transformation, Window, div, prelude::*, px, relative, svg,
};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeTone {
    Neutral,
    Accent,
    Success,
    Warning,
    Danger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
    Danger,
    Success,
}

/// Renders an embedded vector SVG icon tinted with `color`.
pub fn icon(path: &'static str, size_px: f32, color: Hsla) -> impl IntoElement {
    svg()
        .path(path)
        .size(px(size_px))
        .text_color(color)
        .flex_none()
}

/// Renders a smoothly spinning icon using GPUI's native `AnimationExt::with_animation`.
pub fn spinning_icon(
    id: impl Into<ElementId>,
    path: &'static str,
    size_px: f32,
    color: Hsla,
) -> impl IntoElement {
    svg()
        .path(path)
        .size(px(size_px))
        .text_color(color)
        .flex_none()
        .with_animation(
            id,
            Animation::new(Duration::from_millis(900)).repeat(),
            |el, delta| el.with_transformation(Transformation::rotate(gpui::percentage(delta))),
        )
}

/// Semantic pill badge with crisp 1px border and soft tinted background.
pub fn badge(label: impl Into<SharedString>, tone: BadgeTone, theme: &AppTheme) -> Div {
    let (bg, border, fg) = match tone {
        BadgeTone::Neutral => (theme.surface_elevated, theme.border, theme.text_secondary),
        BadgeTone::Accent => (theme.accent_soft, theme.accent_border, theme.accent),
        BadgeTone::Success => (theme.success_soft, theme.success_border, theme.success),
        BadgeTone::Warning => (theme.warning_soft, theme.warning_border, theme.warning),
        BadgeTone::Danger => (theme.danger_soft, theme.danger_border, theme.danger),
    };

    div()
        .flex()
        .flex_none()
        .items_center()
        .gap_1()
        .px_2()
        .py(px(2.0))
        .rounded_full()
        .bg(bg)
        .border_1()
        .border_color(border)
        .text_xs()
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(fg)
        .child(label.into())
}

/// Fluent-inspired elevated card container.
pub fn card(theme: &AppTheme) -> Div {
    div()
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .bg(theme.surface)
        .border_1()
        .border_color(theme.border)
        .rounded_xl()
        .p_4()
}

/// Compact KPI / telemetry metric tile.
pub fn stat_tile(
    label: impl Into<SharedString>,
    value: impl Into<SharedString>,
    subtext: impl Into<SharedString>,
    accent_color: Hsla,
    theme: &AppTheme,
) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .gap_1()
        .p_3()
        .rounded_lg()
        .bg(theme.surface_elevated)
        .border_1()
        .border_color(theme.border_subtle)
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(theme.text_muted)
                .child(label.into()),
        )
        .child(
            div()
                .text_xl()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(accent_color)
                .child(value.into()),
        )
        .child(
            div()
                .text_xs()
                .text_color(theme.text_secondary)
                .child(subtext.into()),
        )
}

/// Reusable interactive button with semantic variants, hover/active states, and disabled handling.
pub fn action_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_path: Option<&'static str>,
    variant: ButtonVariant,
    disabled: bool,
    theme: &AppTheme,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let (bg, hover_bg, border, fg) = match variant {
        ButtonVariant::Primary => (
            theme.accent,
            theme.accent_hover,
            theme.accent,
            theme.text_on_accent,
        ),
        ButtonVariant::Secondary => (
            theme.surface_elevated,
            theme.surface_hover,
            theme.border,
            theme.text_primary,
        ),
        ButtonVariant::Ghost => (
            gpui::transparent_black(),
            theme.surface_hover,
            gpui::transparent_black(),
            theme.text_secondary,
        ),
        ButtonVariant::Danger => (
            theme.danger_soft,
            theme.danger_border,
            theme.danger_border,
            theme.danger,
        ),
        ButtonVariant::Success => (
            theme.success_soft,
            theme.success_border,
            theme.success_border,
            theme.success,
        ),
    };

    let base = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap_2()
        .px_3()
        .py(px(7.0))
        .rounded_lg()
        .bg(bg)
        .border_1()
        .border_color(border)
        .text_sm()
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(fg)
        .when_some(icon_path, |el, path| el.child(icon(path, 14.0, fg)))
        .child(label.into());

    if disabled {
        base.opacity(0.45).cursor_default()
    } else {
        base.cursor_pointer()
            .hover(move |s| s.bg(hover_bg))
            .active(|s| s.opacity(0.88))
            .on_click(move |_, window, cx| on_click(window, cx))
    }
}

/// Interactive Fluent-style toggle switch with crisp thumb alignment.
pub fn toggle_switch(
    id: impl Into<ElementId>,
    checked: bool,
    theme: &AppTheme,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let track_bg = if checked {
        theme.accent
    } else {
        theme.surface_active
    };
    let thumb_color = if checked {
        theme.text_on_accent
    } else {
        theme.text_secondary
    };

    div()
        .id(id)
        .flex()
        .items_center()
        .w(px(36.0))
        .h(px(20.0))
        .p(px(2.0))
        .rounded_full()
        .bg(track_bg)
        .border_1()
        .border_color(if checked { theme.accent } else { theme.border })
        .cursor_pointer()
        .when(checked, |el| el.justify_end())
        .when(!checked, |el| el.justify_start())
        .on_click(move |_, window, cx| on_toggle(window, cx))
        .child(
            div()
                .size(px(14.0))
                .rounded_full()
                .bg(thumb_color),
        )
}

/// Horizontal determinate progress or latency bar.
pub fn progress_bar(fraction: f32, fill_color: Hsla, height_px: f32, theme: &AppTheme) -> Div {
    let clamped = fraction.clamp(0.0, 1.0);
    div()
        .w_full()
        .h(px(height_px))
        .rounded_full()
        .bg(theme.surface_active)
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(relative(clamped))
                .rounded_full()
                .bg(fill_color),
        )
}

/// Standardized view section header with title, subtitle, and optional right-side controls slot.
pub fn section_header(
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    theme: &AppTheme,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .text_base()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme.text_primary)
                .child(title.into()),
        )
        .child(
            div()
                .text_xs()
                .text_color(theme.text_secondary)
                .child(subtitle.into()),
        )
}
