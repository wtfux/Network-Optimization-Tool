use crate::components::{
    BadgeTone, ButtonVariant, ScrollAreaState, action_button, badge, card, icon, section_header,
    toggle_switch, with_vertical_scrollbar,
};
use crate::state::AppStore;
use crate::theme::{AppTheme, BackdropMaterial, CatppuccinFlavor, hex_alpha};
use gpui::{Context, Entity, IntoElement, div, prelude::*, px};

pub fn render_settings(
    store_entity: &Entity<AppStore>,
    scroll: ScrollAreaState,
    cx: &mut Context<crate::shell::NetOptShell>,
) -> impl IntoElement {
    let theme = AppTheme::current(cx).clone();
    let store = store_entity.read(cx);
    let dry_run = store.dry_run;
    let is_admin = store.privilege.is_admin();
    let active_flavor = theme.flavor;

    let store_dry = store_entity.clone();
    let store_elevate = store_entity.clone();

    let content = div()
        .id("settings-scroll")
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
        .child(section_header(
            "Client Preferences & Catppuccin Theme",
            "Select a Catppuccin flavor, Windows 11 Mica backdrop surface, and UAC execution safety.",
            &theme,
        ))
        // Catppuccin Theme & Windows 11 Surface Card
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
                                .child(icon("icons/palette.svg", 16.0, theme.accent))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(theme.text_primary)
                                        .child("Catppuccin Color Schemes"),
                                ),
                        )
                        .child(badge(
                            format!("Catppuccin {}", active_flavor.label()),
                            BadgeTone::Accent,
                            &theme,
                        )),
                )
                // All 4 Catppuccin Flavors
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(theme.text_secondary)
                                .child("Flavor (Cycle anytime with Ctrl+T or the titlebar palette icon)"),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_3()
                                .children(CatppuccinFlavor::ALL.iter().copied().map(|flavor| {
                                    let selected = flavor == active_flavor;
                                    let fp = flavor.palette();

                                    div()
                                        .id(("set-flavor", flavor as usize))
                                        .flex()
                                        .flex_col()
                                        .gap_2()
                                        .w(px(210.0))
                                        .p_3()
                                        .rounded_xl()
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
                                                        .text_sm()
                                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                                        .text_color(theme.text_primary)
                                                        .child(format!(
                                                            "Catppuccin {}",
                                                            flavor.label()
                                                        )),
                                                )
                                                .when(selected, |el| {
                                                    el.child(icon(
                                                        "icons/check.svg",
                                                        13.0,
                                                        theme.accent,
                                                    ))
                                                }),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(theme.text_secondary)
                                                .child(flavor.subtitle()),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_1()
                                                .pt_1()
                                                .child(color_chip(fp.crust, theme.border))
                                                .child(color_chip(fp.mantle, theme.border))
                                                .child(color_chip(fp.base, theme.border))
                                                .child(color_chip(fp.surface1, theme.border))
                                                .child(color_chip(fp.mauve, theme.border))
                                                .child(color_chip(fp.green, theme.border))
                                                .child(color_chip(fp.red, theme.border)),
                                        )
                                })),
                        ),
                )
                // Windows 11 Backdrop Material
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_4()
                        .pt_3()
                        .border_t_1()
                        .border_color(theme.border_subtle)
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(theme.text_primary)
                                        .child("Window Backdrop Material"),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.text_secondary)
                                        .child("Leverages GPUI 0.3 native DWM Mica backdrop translucency on Windows 11."),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .children(
                                    [
                                        BackdropMaterial::Mica,
                                        BackdropMaterial::MicaAlt,
                                        BackdropMaterial::Opaque,
                                    ]
                                    .into_iter()
                                    .map(|mat| {
                                        let active = theme.backdrop == mat;
                                        action_button(
                                            ("backdrop", mat as usize),
                                            mat.label(),
                                            None,
                                            if active {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Secondary
                                            },
                                            false,
                                            &theme,
                                            move |window, cx| {
                                                let flavor = AppTheme::current(cx).flavor;
                                                cx.set_global(AppTheme::build(flavor, mat));
                                                window.set_background_appearance(mat.to_gpui());
                                                window.refresh();
                                            },
                                        )
                                    }),
                                ),
                        ),
                ),
        )
        // Execution Safety & Elevation
        .child(
            card(&theme)
                .gap_4()
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.text_primary)
                        .child("Execution Safety & Security Token"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(theme.text_primary)
                                        .child("Dry-Run Simulation Mode (Ctrl+D)"),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.text_secondary)
                                        .child("Preview optimization plans, DNS updates, and full reverts without writing to HKLM or netsh."),
                                ),
                        )
                        .child(toggle_switch(
                            "settings-dry-run",
                            dry_run,
                            &theme,
                            move |_, cx| {
                                store_dry.update(cx, |s, cx| s.toggle_dry_run(cx));
                            },
                        )),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .pt_3()
                        .border_t_1()
                        .border_color(theme.border_subtle)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(icon(
                                    if is_admin {
                                        "icons/shield.svg"
                                    } else {
                                        "icons/shield_alert.svg"
                                    },
                                    18.0,
                                    if is_admin {
                                        theme.success
                                    } else {
                                        theme.warning
                                    },
                                ))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.0))
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(gpui::FontWeight::MEDIUM)
                                                .text_color(theme.text_primary)
                                                .child(if is_admin {
                                                    "Running with Administrator Privileges"
                                                } else {
                                                    "Running as Standard User (Read-Only Telemetry)"
                                                }),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(theme.text_secondary)
                                                .child("Writing HKLM NIC driver keys, TCP globals, and DNS settings requires an elevated Windows token."),
                                        ),
                                ),
                        )
                        .child(if is_admin {
                            badge("ELEVATED TOKEN", BadgeTone::Success, &theme).into_any_element()
                        } else {
                            action_button(
                                "settings-elevate",
                                "Relaunch as Administrator",
                                Some("icons/shield.svg"),
                                ButtonVariant::Primary,
                                false,
                                &theme,
                                move |window, cx| {
                                    store_elevate.update(cx, |s, cx| s.request_elevation(window, cx));
                                },
                            )
                            .into_any_element()
                        }),
                ),
        )
        // Keyboard Shortcuts Card
        .child(
            card(&theme)
                .gap_3()
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.text_primary)
                        .child("Keyboard Shortcuts"),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_3()
                        .children(
                            [
                                ("Ctrl+1..5", "Switch views"),
                                ("Ctrl+R", "Rescan NIC & Registry"),
                                ("Ctrl+T", "Cycle Catppuccin flavor"),
                                ("Ctrl+D", "Toggle Dry-Run simulation"),
                                ("Escape", "Dismiss modal / palette"),
                                ("Ctrl+Q", "Exit application"),
                            ]
                            .into_iter()
                            .map(|(keys, desc)| {
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .px_3()
                                    .py(px(6.0))
                                    .rounded_lg()
                                    .bg(theme.surface_elevated)
                                    .border_1()
                                    .border_color(theme.border_subtle)
                                    .child(badge(keys, BadgeTone::Accent, &theme))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.text_secondary)
                                            .child(desc),
                                    )
                            }),
                        ),
                ),
        );

    with_vertical_scrollbar(content, scroll, &theme)
}

fn color_chip(rgb24: u32, border: gpui::Hsla) -> impl IntoElement {
    div()
        .size(px(14.0))
        .rounded_full()
        .bg(hex_alpha(rgb24, 0xFF))
        .border_1()
        .border_color(border)
}
