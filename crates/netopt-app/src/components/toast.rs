use crate::components::primitives::icon;
use crate::state::{AppStore, ToastKind};
use crate::theme::AppTheme;
use gpui::{Context, Entity, IntoElement, div, prelude::*, px};

/// Floating bottom-right toast stack with auto-dismiss and manual close.
pub fn render_toasts(
    store_entity: &Entity<AppStore>,
    cx: &mut Context<crate::shell::NetOptShell>,
) -> Option<impl IntoElement> {
    let theme = AppTheme::current(cx).clone();
    let toasts = store_entity.read(cx).toasts.clone();
    if toasts.is_empty() {
        return None;
    }

    Some(
        div()
            .absolute()
            .right_4()
            .bottom_4()
            .flex()
            .flex_col()
            .gap_2()
            .w(px(340.0))
            .children(toasts.into_iter().map(|toast| {
                let accent = match toast.kind {
                    ToastKind::Info => theme.accent,
                    ToastKind::Success => theme.success,
                    ToastKind::Warning => theme.warning,
                    ToastKind::Error => theme.danger,
                };
                let store_dismiss = store_entity.clone();
                let toast_id = toast.id;

                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap_3()
                    .p_3()
                    .rounded_xl()
                    .bg(theme.surface_elevated)
                    .border_1()
                    .border_color(theme.border)
                    .border_l(px(3.0))
                    .border_color(accent)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .flex_1()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(theme.text_primary)
                                    .child(toast.title),
                            )
                            .when_some(toast.detail, |el, detail| {
                                el.child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.text_secondary)
                                        .child(detail),
                                )
                            }),
                    )
                    .child(
                        div()
                            .id(("toast-close", toast_id))
                            .cursor_pointer()
                            .p(px(2.0))
                            .rounded_sm()
                            .hover(|s| s.bg(theme.surface_hover))
                            .on_click(move |_, _, cx| {
                                store_dismiss.update(cx, |s, cx| s.dismiss_toast(toast_id, cx));
                            })
                            .child(icon("icons/x.svg", 12.0, theme.text_muted)),
                    )
            })),
    )
}
