//! One rendered line: selection band, text, and caret.

use gpui_kit::{
    IntoElement, ParentElement, Pixels, SharedString, Styled, StyledText, TextRun,
    component::{Theme, h_flex},
    div,
    prelude::FluentBuilder,
    px,
};

use super::selection::SelectionSegment;
use crate::workspace::EditorMetrics;

/// Everything painted around one line's text.
pub struct LineDecorations {
    pub caret_x: Option<Pixels>,
    pub segment: Option<SelectionSegment>,
    pub runs: Vec<TextRun>,
    pub find_spans: Vec<(f32, f32, bool)>,
}

pub fn line_row(
    theme: &Theme,
    line_text: &str,
    mono: &SharedString,
    metrics: EditorMetrics,
    gutter_width: f32,
    decorations: LineDecorations,
) -> impl IntoElement {
    let line_height = metrics.line_height;
    let LineDecorations {
        caret_x,
        segment,
        runs,
        find_spans,
    } = decorations;
    h_flex()
        .relative()
        .h(px(line_height))
        .items_center()
        .when_some(segment, |this, segment| {
            this.child(
                div()
                    .absolute()
                    .left(px(gutter_width + segment.start))
                    .top_0()
                    .w(px((segment.end - segment.start).max(2.0)))
                    .h(px(line_height))
                    .when(segment.round_left, |this| this.rounded_l(px(3.0)))
                    .when(segment.round_right, |this| this.rounded_r(px(3.0)))
                    .bg(theme.list_active),
            )
        })
        .child(div().flex_shrink_0().w(px(gutter_width)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .h(px(line_height))
                .whitespace_nowrap()
                .children(find_spans.into_iter().map(|(start, end, current)| {
                    div()
                        .absolute()
                        .left(px(start))
                        .top(px(2.0))
                        .w(px((end - start).max(2.0)))
                        .h(px(16.0))
                        .rounded(px(2.0))
                        .bg(if current {
                            theme.warning.opacity(0.45)
                        } else {
                            theme.warning.opacity(0.22)
                        })
                }))
                .font_family(mono.clone())
                .text_size(px(metrics.font_size))
                .line_height(px(line_height))
                .text_color(
                    theme
                        .highlight_theme
                        .style
                        .editor_foreground
                        .unwrap_or(theme.foreground),
                )
                .when(!line_text.is_empty(), |this| {
                    // One shaped line with styled runs: splitting the text into
                    // separate elements would change glyph widths.
                    this.child(
                        StyledText::new(SharedString::from(line_text.to_string())).with_runs(runs),
                    )
                })
                .when_some(caret_x, |this, x| {
                    // Absolute so the caret never changes the line's width.
                    this.child(
                        div()
                            .absolute()
                            .left(x)
                            .top(px(2.0))
                            .w(px(1.5))
                            .h(px(16.0))
                            .bg(theme.foreground),
                    )
                }),
        )
}
