use crate::theme::AppTheme;
use gpui::{
    Bounds, Corners, Div, Edges, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, PaintQuad, Pixels, ScrollHandle, canvas, div, point, prelude::*, px, size,
};
use std::cell::Cell;
use std::rc::Rc;

/// Persistent scroll + drag state for a single scrollable section or sub-section.
#[derive(Clone)]
pub struct ScrollAreaState {
    pub handle: ScrollHandle,
    /// When dragging the thumb, stores the pointer offset from the top of the thumb.
    drag_grab_offset: Rc<Cell<Option<f32>>>,
}

impl Default for ScrollAreaState {
    fn default() -> Self {
        Self::new()
    }
}

impl ScrollAreaState {
    pub fn new() -> Self {
        Self {
            handle: ScrollHandle::new(),
            drag_grab_offset: Rc::new(Cell::new(None)),
        }
    }
}

/// Wraps any scrollable `Stateful<Div>` with a matching, always-visible (when overflowing),
/// click-and-drag vertical scrollbar on the right edge.
pub fn with_vertical_scrollbar(
    content: impl IntoElement,
    scroll: ScrollAreaState,
    theme: &AppTheme,
) -> Div {
    div()
        .relative()
        .flex()
        .flex_1()
        .size_full()
        .min_h_0()
        .min_w_0()
        .child(content)
        .child(vertical_scrollbar(scroll, theme))
}

/// Renders a themed vertical scrollbar overlay docked to the right edge of its relative parent.
pub fn vertical_scrollbar(scroll: ScrollAreaState, theme: &AppTheme) -> Div {
    let track_bg = theme.border_subtle;
    let thumb_idle = theme.text_muted.opacity(0.45);
    let thumb_active = theme.accent.opacity(0.85);
    let thumb_border = theme.border;

    let handle_paint = scroll.handle.clone();
    let drag_paint = scroll.drag_grab_offset.clone();

    div()
        .absolute()
        .top(px(4.0))
        .bottom(px(4.0))
        .right(px(3.0))
        .w(px(10.0))
        .child(
            canvas(
                move |bounds, _window, _cx| bounds,
                move |bounds: Bounds<Pixels>, _, window, _cx| {
                    let max_y: f32 = handle_paint.max_offset().y.into();
                    let viewport_h: f32 = handle_paint.bounds().size.height.into();
                    let track_h: f32 = bounds.size.height.into();
                    let track_top: f32 = bounds.origin.y.into();
                    let track_left: f32 = bounds.origin.x.into();
                    let track_w: f32 = bounds.size.width.into();

                    // Only draw when content actually overflows vertically
                    if max_y <= 1.0 || viewport_h <= 1.0 || track_h <= 16.0 {
                        return;
                    }

                    let total_h = viewport_h + max_y;
                    let thumb_h = ((viewport_h / total_h) * track_h).clamp(28.0, track_h);
                    let current_scroll_y = (-f32::from(handle_paint.offset().y)).clamp(0.0, max_y);
                    let travel = (track_h - thumb_h).max(1.0);
                    let thumb_y = track_top + (current_scroll_y / max_y) * travel;

                    let is_dragging = drag_paint.get().is_some();

                    // Paint subtle rounded track
                    let track_bounds = Bounds::new(
                        point(px(track_left + 1.0), px(track_top)),
                        size(px((track_w - 2.0).max(4.0)), px(track_h)),
                    );
                    window.paint_quad(PaintQuad {
                        bounds: track_bounds,
                        corner_radii: Corners::all(px(4.0)),
                        background: track_bg.into(),
                        border_widths: Edges::default(),
                        border_color: gpui::transparent_black(),
                        border_style: Default::default(),
                    });

                    // Paint rounded pill thumb
                    let thumb_bounds = Bounds::new(
                        point(px(track_left + 1.0), px(thumb_y)),
                        size(px((track_w - 2.0).max(4.0)), px(thumb_h)),
                    );
                    window.paint_quad(PaintQuad {
                        bounds: thumb_bounds,
                        corner_radii: Corners::all(px(4.0)),
                        background: if is_dragging {
                            thumb_active.into()
                        } else {
                            thumb_idle.into()
                        },
                        border_widths: Edges::all(px(1.0)),
                        border_color: if is_dragging {
                            thumb_active
                        } else {
                            thumb_border
                        },
                        border_style: Default::default(),
                    });

                    // Mouse-down: grab thumb or jump to clicked track position
                    let handle_down = handle_paint.clone();
                    let drag_down = drag_paint.clone();
                    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                        if phase != gpui::DispatchPhase::Bubble
                            || event.button != MouseButton::Left
                            || !bounds.contains(&event.position)
                        {
                            return;
                        }
                        cx.stop_propagation();
                        let click_y: f32 = event.position.y.into();
                        if click_y >= thumb_y && click_y <= thumb_y + thumb_h {
                            drag_down.set(Some(click_y - thumb_y));
                        } else {
                            // Jump thumb center to click position and begin dragging
                            let target_top =
                                (click_y - track_top - thumb_h * 0.5).clamp(0.0, travel);
                            let new_scroll_y = (target_top / travel) * max_y;
                            let cur = handle_down.offset();
                            handle_down.set_offset(point(cur.x, px(-new_scroll_y)));
                            drag_down.set(Some(thumb_h * 0.5));
                        }
                        window.refresh();
                    });

                    // Mouse-move: drag thumb smoothly across track
                    let handle_move = handle_paint.clone();
                    let drag_move = drag_paint.clone();
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _cx| {
                        if phase != gpui::DispatchPhase::Bubble {
                            return;
                        }
                        let Some(grab) = drag_move.get() else {
                            return;
                        };
                        if event.pressed_button != Some(MouseButton::Left) {
                            drag_move.set(None);
                            window.refresh();
                            return;
                        }
                        let move_y: f32 = event.position.y.into();
                        let target_top = (move_y - track_top - grab).clamp(0.0, travel);
                        let new_scroll_y = (target_top / travel) * max_y;
                        let cur = handle_move.offset();
                        handle_move.set_offset(point(cur.x, px(-new_scroll_y)));
                        window.refresh();
                    });

                    // Mouse-up: release drag
                    let drag_up = drag_paint.clone();
                    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, _cx| {
                        if phase == gpui::DispatchPhase::Bubble
                            && event.button == MouseButton::Left
                            && drag_up.get().is_some()
                        {
                            drag_up.set(None);
                            window.refresh();
                        }
                    });
                },
            )
            .size_full(),
        )
}
