//! Opaque line-number column.
//!
//! It lives inside the scrolling content, aligned with the first rendered row,
//! so it follows vertical scrolling exactly instead of lagging a frame behind
//! animated scrolling. `left` pins it to the viewport when the text is
//! scrolled horizontally, and its right edge is the single separator between
//! the gutter and the code.

use gpui_kit::{Hsla, IntoElement, ParentElement, SharedString, Styled, component::Theme, div, px};

use crate::workspace::EditorMetrics;

/// What the gutter paints for one frame.
pub struct GutterFrame<'a> {
    pub theme: &'a Theme,
    pub editor_background: Hsla,
    pub mono: &'a SharedString,
    pub metrics: EditorMetrics,
    pub width: f32,
    pub first: usize,
    pub last: usize,
    pub left: f32,
}

pub fn gutter_column(frame: GutterFrame<'_>) -> impl IntoElement {
    let GutterFrame {
        theme,
        editor_background,
        mono,
        metrics,
        width: gutter_width,
        first,
        last,
        left,
    } = frame;
    // `last` is exclusive: the final rendered row has index `last - 1`.
    let numbers = ((first + 1)..=last)
        .map(|number| number.to_string())
        .collect::<Vec<_>>()
        .join("\n");

    div()
        .absolute()
        .top(px(first as f32 * metrics.line_height))
        .left(px(left))
        .w(px(gutter_width))
        .h(px((last - first) as f32 * metrics.line_height))
        .bg(editor_background)
        .border_r_1()
        .border_color(theme.border)
        .overflow_hidden()
        .pr(px(8.0))
        .text_right()
        .font_family(mono.clone())
        .text_size(px(metrics.font_size))
        .line_height(px(metrics.line_height))
        .text_color(
            theme
                .highlight_theme
                .style
                .editor_line_number
                .unwrap_or(theme.muted_foreground),
        )
        .child(SharedString::from(numbers))
}

pub fn gutter_width(line_count: usize) -> f32 {
    let digits = line_count.max(1).to_string().len();
    14.0 + digits as f32 * 7.0
}
