use crate::theme::AppTheme;
use gpui::{
    Bounds, Hsla, IntoElement, LineCap, PathBuilder, PathStyle, Pixels, StrokeOptions, canvas, div,
    point, prelude::*, px,
};
use std::f32::consts::PI;

/// GPU-rendered radial Health Score Gauge ring powered by GPUI `canvas` + `PathBuilder`.
pub fn health_gauge(score: u8, theme: &AppTheme) -> impl IntoElement {
    let clamped = score.min(100);
    let ring_color: Hsla = if clamped >= 85 {
        theme.success
    } else if clamped >= 50 {
        theme.accent
    } else {
        theme.warning
    };
    let track_color = theme.surface_active;
    let label_color = theme.text_primary;
    let muted_color = theme.text_muted;

    div()
        .relative()
        .size(px(124.0))
        .flex_none()
        .child(
            canvas(
                move |_bounds, _window, _cx| (),
                move |bounds: Bounds<Pixels>, _, window, _cx| {
                    let ox: f32 = bounds.origin.x.into();
                    let oy: f32 = bounds.origin.y.into();
                    let bw: f32 = bounds.size.width.into();
                    let bh: f32 = bounds.size.height.into();
                    let cx_pos = ox + bw * 0.5;
                    let cy_pos = oy + bh * 0.5;
                    let radius = (bw.min(bh) * 0.5) - 9.0;

                    // Full background ring track
                    if let Some(track) = build_arc(cx_pos, cy_pos, radius, 0.0, 2.0 * PI - 0.001, 9.0)
                    {
                        window.paint_path(track, track_color);
                    }

                    // Active compliance arc starting at 12 o'clock (-PI/2)
                    if clamped > 0 {
                        let sweep = (clamped as f32 / 100.0) * (2.0 * PI - 0.01);
                        let start = -PI * 0.5;
                        if let Some(arc) = build_arc(cx_pos, cy_pos, radius, start, sweep, 9.0) {
                            window.paint_path(arc, ring_color);
                        }
                    }
                },
            )
            .size_full(),
        )
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .text_2xl()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(label_color)
                        .child(format!("{clamped}%")),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(muted_color)
                        .child("TUNED"),
                ),
        )
}

fn build_arc(
    cx: f32,
    cy: f32,
    radius: f32,
    start_angle: f32,
    sweep_angle: f32,
    stroke_width: f32,
) -> Option<gpui::Path> {
    let steps = ((sweep_angle.abs() / (2.0 * PI)) * 72.0).ceil().max(12.0) as usize;
    let mut builder = PathBuilder::stroke(px(stroke_width)).with_style(PathStyle::Stroke(
        StrokeOptions {
            line_width: stroke_width,
            line_cap: LineCap::Round,
            ..Default::default()
        },
    ));

    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let angle = start_angle + sweep_angle * t;
        let x = cx + radius * angle.cos();
        let y = cy + radius * angle.sin();
        let pt = point(px(x), px(y));
        if i == 0 {
            builder.move_to(pt);
        } else {
            builder.line_to(pt);
        }
    }

    builder.build().ok()
}
