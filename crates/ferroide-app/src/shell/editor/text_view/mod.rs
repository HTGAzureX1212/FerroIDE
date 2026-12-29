//! Line-oriented text view: virtualized rows, a fixed gutter, and the caret.
//!
//! - [`frame`]: per-frame metrics computed once
//! - [`row`]: one rendered line
//! - [`selection`]: connected selection bands
//! - [`shaping`]: text shaping, measuring, and hit testing

pub mod frame;
pub mod row;
pub mod selection;
pub mod shaping;

use std::{cell::Cell, ops::Range, rc::Rc};

use ferroide_editor::Document;
use gpui_kit::{
    AnyElement, Font, HighlightStyle, Hsla, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Pixels, Point, SharedString, StatefulInteractiveElement, Styled, TextRun,
    Window,
    component::{ElementExt, Theme, v_flex},
    div,
    prelude::FluentBuilder,
    px,
};

use self::{
    frame::FrameInfo,
    row::line_row,
    selection::selection_segment,
    shaping::{hit_test, measure_prefix},
};
use super::highlight::HighlighterState;
use crate::workspace::{self, FindState, Workspace};

pub const TOP_PADDING: f32 = 6.0;

/// Render the active document's text.
///
/// Only the lines near the viewport are built; zero-height-cost spacers stand
/// in for the rows above and below, so the scroll extent and hit testing stay
/// exact for the whole document.
pub fn text_view(theme: &Theme, workspace: &Workspace, window: &Window) -> AnyElement {
    let Some(document) = workspace.editor.active_document() else {
        return div().into_any_element();
    };
    let Some(document_id) = workspace.editor.active_id() else {
        return div().into_any_element();
    };
    let scroll = &workspace.editor_scroll;
    let scroll_to_caret = &workspace.scroll_to_caret;
    let caret_visible = workspace.caret_visible.get();
    let mono = theme.mono_font_family.clone();
    let metrics = workspace.editor_metrics;
    let line_height = metrics.line_height;
    let line_count = document.line_count().max(1);
    let gutter = gutter_width(line_count);
    let origin = Rc::new(Cell::new(Point::<Pixels>::default()));
    let frame = FrameInfo::new(document, window, &mono, metrics, theme);
    let text = document.text();

    // GPUI stores the scroll offset as a non-positive value, so negate it
    // into a "distance scrolled down" that starts at zero.
    let offset = scroll.offset();
    let mut scroll_y = (-f32::from(offset.y)).max(0.0);
    let viewport_height = f32::from(scroll.bounds().size.height);

    // Reveal the caret once after keyboard editing, without fighting the user
    // when they scroll away from it.
    if scroll_to_caret.replace(false) {
        let caret_top = TOP_PADDING + frame.caret_line as f32 * line_height;
        let caret_bottom = caret_top + line_height;
        if caret_top < scroll_y {
            scroll_y = caret_top;
        } else if viewport_height > 0.0 && caret_bottom > scroll_y + viewport_height {
            scroll_y = caret_bottom - viewport_height;
        }
        if (scroll_y - (-f32::from(offset.y)).max(0.0)).abs() > f32::EPSILON {
            scroll.set_offset(Point::new(offset.x, px(-scroll_y)));
        }
    }

    let first =
        (((scroll_y - TOP_PADDING).max(0.0) / line_height).floor() as usize).min(line_count - 1);
    // The viewport size is from the previous frame; a generous fallback and
    // overscan cover the first frame and fast scrolling.
    let visible = if viewport_height > 0.0 {
        (viewport_height / line_height).ceil() as usize + 1
    } else {
        100
    };
    const OVERSCAN: usize = 6;
    let start = first.saturating_sub(OVERSCAN).min(line_count - 1);
    let end = (first + visible + OVERSCAN).min(line_count);
    let top_spacer = start * line_height as usize;
    let bottom_spacer = (line_count - end) * line_height as usize;
    let editor_background = theme
        .highlight_theme
        .style
        .editor_background
        .unwrap_or(theme.background);

    // Highlight the rendered byte range once per frame. The highlighter
    // re-parses only when the document revision changes.
    let byte_range = document.line_range(start).start..document.line_range(end - 1).end;
    let grammar = document
        .path()
        .map(|path| workspace.languages.language_for_path(path.as_path()))
        .and_then(|id| workspace.languages.descriptor(id))
        .and_then(|descriptor| descriptor.grammar.clone())
        .unwrap_or_else(|| "text".to_string());
    let styles = {
        let mut cache = workspace.highlighter.borrow_mut();
        let highlighter = cache.get_or_insert_with(|| HighlighterState::new(document_id));
        highlighter.styles(
            document_id,
            document,
            &grammar,
            byte_range,
            &theme.highlight_theme,
        )
    };

    div()
        .relative()
        .flex_1()
        .min_h_0()
        .w_full()
        .child(
            div()
                .id("editor-text")
                .size_full()
                .py(px(TOP_PADDING))
                .overflow_scroll()
                .track_scroll(scroll)
                .on_mouse_down(MouseButton::Left, {
                    let origin = origin.clone();
                    let mono = mono.clone();
                    move |event, window, cx| {
                        let handle = cx.global::<Workspace>().editor_focus.clone();
                        window.focus(&handle, cx);

                        if let Some(offset) =
                            hit_test(window, cx, origin.get(), event.position, &mono, gutter)
                        {
                            workspace::mouse_down(
                                cx,
                                offset,
                                event.click_count,
                                event.modifiers.shift,
                            );
                        }
                    }
                })
                .on_mouse_move({
                    let origin = origin.clone();
                    let mono = mono.clone();
                    move |event, window, cx| {
                        if cx.global::<Workspace>().mouse_anchor.is_none() {
                            return;
                        }
                        if let Some(offset) =
                            hit_test(window, cx, origin.get(), event.position, &mono, gutter)
                        {
                            workspace::mouse_drag(cx, offset);
                        }
                    }
                })
                .on_mouse_up(MouseButton::Left, |_, _, cx| workspace::mouse_up(cx))
                .on_mouse_up_out(MouseButton::Left, |_, _, cx| workspace::mouse_up(cx))
                .child(
                    v_flex()
                        .on_prepaint({
                            let origin = origin.clone();
                            move |bounds, _, _| origin.set(bounds.origin)
                        })
                        .when(top_spacer > 0, |this| {
                            this.child(div().h(px(top_spacer as f32)))
                        })
                        .children((start..end).map(|line| {
                            let caret_x = (caret_visible && line == frame.caret_line).then(|| {
                                let range = document.line_range(line);
                                let caret = frame.caret.get().clamp(range.start, range.end);
                                measure_prefix(
                                    window,
                                    &text[range.start..caret],
                                    &mono,
                                    metrics,
                                    theme,
                                )
                            });
                            let segment =
                                selection_segment(document, line, window, &mono, theme, &frame);
                            let line_range = document.line_range(line);
                            let runs = line_runs(line_range.clone(), &styles, &mono, theme);
                            let find_spans = find_spans(
                                document,
                                &workspace.find,
                                line_range.clone(),
                                window,
                                &mono,
                                metrics,
                                theme,
                            );
                            line_row(
                                theme,
                                &text[line_range],
                                &mono,
                                metrics,
                                gutter,
                                row::LineDecorations {
                                    caret_x,
                                    segment,
                                    runs,
                                    find_spans,
                                },
                            )
                        }))
                        .when(bottom_spacer > 0, |this| {
                            this.child(div().h(px(bottom_spacer as f32)))
                        })
                        // Inside the scroll content, so the numbers move with
                        // the text during fast scrolling. Pinned horizontally
                        // with the (one-frame-old) horizontal offset.
                        .child(gutter_column(GutterFrame {
                            theme,
                            editor_background,
                            mono: &mono,
                            metrics,
                            width: gutter,
                            first: start,
                            last: end,
                            left: -f32::from(offset.x).max(0.0),
                        })),
                ),
        )
        .child(
            // Overlay scrollbar on the editor's right edge; the theme's
            // scrollbar mode decides when it is visible.
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .right_0()
                .w(gpui_kit::base::Scrollbar::width())
                .child(
                    gpui_kit::base::Scrollbar::vertical(scroll)
                        .viewport_from_layout()
                        .max_fps(60),
                ),
        )
        .into_any_element()
}

/// Find-match bands for one line, in text coordinates.
fn find_spans(
    document: &Document,
    find: &FindState,
    line: Range<usize>,
    window: &Window,
    mono: &SharedString,
    metrics: crate::workspace::EditorMetrics,
    theme: &Theme,
) -> Vec<(f32, f32, bool)> {
    if find.matches.is_empty() {
        return Vec::new();
    }

    let text = document.text();
    let first = find
        .matches
        .partition_point(|range| range.end <= line.start);
    let mut spans = Vec::new();

    for (index, range) in find.matches.iter().enumerate().skip(first) {
        if range.start >= line.end {
            break;
        }
        let start = range.start.max(line.start);
        let end = range.end.min(line.end);
        if start >= end {
            continue;
        }

        let x0 = f32::from(measure_prefix(
            window,
            &text[line.start..start],
            mono,
            metrics,
            theme,
        ));
        let x1 = f32::from(measure_prefix(
            window,
            &text[line.start..end],
            mono,
            metrics,
            theme,
        ));
        spans.push((x0, x1, find.current == Some(index)));
    }

    spans
}

/// Build styled text runs for one line from document-wide highlight spans.
///
/// Highlight spans cover the whole requested range, but clipping to the line
/// can still leave gaps; those are filled with the default foreground so the
/// runs always consume exactly the line's bytes.
fn line_runs(
    line: Range<usize>,
    styles: &[(Range<usize>, HighlightStyle)],
    mono: &SharedString,
    theme: &Theme,
) -> Vec<TextRun> {
    let default_color = theme
        .highlight_theme
        .style
        .editor_foreground
        .unwrap_or(theme.foreground);
    let mut runs = Vec::new();
    let mut cursor = line.start;

    for (span, style) in styles {
        let start = span.start.max(line.start).max(cursor);
        let end = span.end.min(line.end);
        if end <= start {
            continue;
        }

        if start > cursor {
            runs.push(run(cursor..start, default_color, mono));
        }
        runs.push(run(start..end, style.color.unwrap_or(default_color), mono));
        cursor = end;

        if cursor >= line.end {
            break;
        }
    }

    if cursor < line.end {
        runs.push(run(cursor..line.end, default_color, mono));
    }

    runs
}

fn run(range: Range<usize>, color: Hsla, mono: &SharedString) -> TextRun {
    TextRun {
        len: range.len(),
        font: Font {
            family: mono.clone(),
            ..Default::default()
        },
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    }
}

/// Opaque line-number column.
///
/// It lives inside the scrolling content, aligned with the first rendered row,
/// so it follows vertical scrolling exactly instead of lagging a frame behind
/// animated scrolling. `left` pins it to the viewport when the text is
/// scrolled horizontally, and its right edge is the single separator between
/// the gutter and the code.
/// What the gutter paints for one frame.
struct GutterFrame<'a> {
    theme: &'a Theme,
    editor_background: Hsla,
    mono: &'a SharedString,
    metrics: crate::workspace::EditorMetrics,
    width: f32,
    first: usize,
    last: usize,
    left: f32,
}

fn gutter_column(frame: GutterFrame<'_>) -> impl IntoElement {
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

fn gutter_width(line_count: usize) -> f32 {
    let digits = line_count.max(1).to_string().len();
    14.0 + digits as f32 * 7.0
}
