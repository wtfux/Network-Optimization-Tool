use crate::components::primitives::{BadgeTone, badge, icon};
use crate::theme::{AppTheme, CatppuccinFlavor, hex_alpha};
use gpui::{Context, IntoElement, div, prelude::*, px};

/// Floating Catppuccin theme picker anchored beneath the titlebar Color Palette icon.
/// Displays all 4 official Catppuccin flavors with their default color palettes.
pub fn render_palette_popover(
    cx: &mut Context<crate::shell::NetOptShell>,
) -> impl IntoElement {
    let theme = AppTheme::current(cx).clone();
    let active_flavor = theme.flavor;

    div()
        .id("palette-scrim")
        .absolute()
        .inset_0()
        .on_click(cx.listener(|this, _, _, cx| {
            this.close_palette_popover(cx);
        }))
        .child(
            div()
                .id("palette-popover")
                .absolute()
                .top(px(46.0))
                .right(px(142.0))
                .w(px(332.0))
                .p_4()
                .rounded_xl()
                .bg(theme.surface)
                .border_1()
                .border_color(theme.border)
                .flex()
                .flex_col()
                .gap_3()
                .on_click(|_, _, cx| cx.stop_propagation())
                // Header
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
                                .child(icon("icons/palette.svg", 14.0, theme.accent))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(theme.text_primary)
                                        .child("Catppuccin Theme"),
                                ),
                        )
                        .child(badge(active_flavor.label(), BadgeTone::Accent, &theme)),
                )
                // All 4 Catppuccin Flavors
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .children(CatppuccinFlavor::ALL.iter().copied().map(|flavor| {
                            let selected = flavor == active_flavor;
                            let fp = flavor.palette();

                            div()
                                .id(("pop-flavor", flavor as usize))
                                .flex()
                                .flex_col()
                                .gap(px(6.0))
                                .w(px(144.0))
                                .px_3()
                                .py(px(10.0))
                                .rounded_lg()
                                .cursor_pointer()
                                .bg(if selected {
                                    theme.accent_soft
                                } else {
                                    theme.surface_elevated
                                })
                                .border_1()
                                .border_color(if selected {
                                    theme.accent
                                } else {
                                    theme.border_subtle
                                })
                                .hover(|s| s.bg(theme.surface_hover))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.set_flavor(flavor, window, cx);
                                }))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(theme.text_primary)
                                                .child(flavor.label()),
                                        )
                                        .when(selected, |el| {
                                            el.child(icon("icons/check.svg", 11.0, theme.accent))
                                        }),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.text_secondary)
                                        .child(flavor.subtitle()),
                                )
                                // Flavor default palette preview dots
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .pt(px(2.0))
                                        .child(swatch_dot(fp.base, theme.border))
                                        .child(swatch_dot(fp.mantle, theme.border))
                                        .child(swatch_dot(fp.mauve, theme.border))
                                        .child(swatch_dot(fp.green, theme.border))
                                        .child(swatch_dot(fp.red, theme.border)),
                                )
                        })),
                ),
        )
}

fn swatch_dot(rgb24: u32, border: gpui::Hsla) -> impl IntoElement {
    div()
        .size(px(12.0))
        .rounded_full()
        .bg(hex_alpha(rgb24, 0xFF))
        .border_1()
        .border_color(border)
}
