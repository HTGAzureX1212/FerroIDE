//! Line-oriented text view, selection bands, caret, and hit testing.

use std::{cell::Cell, ops::Range, rc::Rc};

use ferroide_editor::{Document, Offset};
use gpui_kit::{
    App, Font, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels, Point,
    ScrollHandle, SharedString, StatefulInteractiveElement, Styled, TextRun, Window,
    component::{ActiveTheme, ElementExt, Theme, h_flex, v_flex},
    div,
    prelude::FluentBuilder,
    px,
};

use crate::workspace::{self, Workspace};

pub const LINE_HEIGHT: f32 = 20.0;
pub const FONT_SIZE: f32 = 13.0;
const TOP_PADDING: f32 = 6.0;

/// Values shared by every line in one frame.
///
/// Computing these once avoids a line-index lookup per line (the caret line
/// used to be recomputed for every row) and repeated selection shaping.
struct FrameInfo {
    selection: Range<usize>,
    selection_start_line: usize,
    selection_end_line: usize,
    caret_line: usize,
    caret: Offset,
    space_width: f32,
}

impl FrameInfo {
    fn new(document: &Document, window: &Window, mono: &SharedString, theme: &Theme) -> Self {
        let selection = document.selection().range();
        let start_line = document.position_of(Offset::new(selection.start)).line;
        let end_position = document.position_of(Offset::new(selection.end));
        // A selection ending at column 0 visually ends on the previous line.
        let end_line = if end_position.column == 0 && end_position.line > start_line {
            end_position.line - 1
        } else {
            end_position.line
        };
        let caret = document.selection().head;

        Self {
            selection,
            selection_start_line: start_line,
            selection_end_line: end_line,
            caret_line: document.position_of(caret).line,
            caret,
            space_width: f32::from(measure_prefix(window, " ", mono, theme)),
        }
    }
}

/// Render the active document's text.
///
/// Only the lines near the viewport are built; zero-height-cost spacers stand
/// in for the rows above and below, so the scroll extent and hit testing stay
/// exact for the whole document.
pub fn text_view(
    theme: &Theme,
    document: &Document,
    window: &Window,
    scroll: &ScrollHandle,
    scroll_to_caret: &Cell<bool>,
    caret_visible: bool,
) -> impl IntoElement {
    let mono = theme.mono_font_family.clone();
    let line_count = document.line_count().max(1);
    let gutter = gutter_width(line_count);
    let origin = Rc::new(Cell::new(Point::<Pixels>::default()));
    let frame = FrameInfo::new(document, window, &mono, theme);
    let text = document.text();

    // GPUI stores the scroll offset as a non-positive value, so negate it
    // into a "distance scrolled down" that starts at zero.
    let offset = scroll.offset();
    let mut scroll_y = (-f32::from(offset.y)).max(0.0);
    let viewport_height = f32::from(scroll.bounds().size.height);

    // Reveal the caret once after keyboard editing, without fighting the user
    // when they scroll away from it.
    if scroll_to_caret.replace(false) {
        let caret_top = TOP_PADDING + frame.caret_line as f32 * LINE_HEIGHT;
        let caret_bottom = caret_top + LINE_HEIGHT;
        if caret_top < scroll_y {
            scroll_y = caret_top;
        } else if viewport_height > 0.0 && caret_bottom > scroll_y + viewport_height {
            scroll_y = caret_bottom - viewport_height;
        }
        if (scroll_y - (-f32::from(offset.y)).max(0.0)).abs() > f32::EPSILON {
            scroll.set_offset(Point::new(offset.x, px(-scroll_y)));
        }
    }

    let first = ((scroll_y - TOP_PADDING).max(0.0) / LINE_HEIGHT).floor() as usize;
    // The viewport size is from the previous frame; a generous fallback and
    // overscan cover the first frame and fast scrolling.
    let visible = if viewport_height > 0.0 {
        (viewport_height / LINE_HEIGHT).ceil() as usize + 1
    } else {
        100
    };
    const OVERSCAN: usize = 6;
    let start = first.saturating_sub(OVERSCAN).min(line_count - 1);
    let end = (first + visible + OVERSCAN).min(line_count);
    let top_spacer = start * LINE_HEIGHT as usize;
    let bottom_spacer = (line_count - end) * LINE_HEIGHT as usize;

    div()
        .id("editor-text")
        .flex_1()
        .min_h_0()
        .w_full()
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
                    workspace::mouse_down(cx, offset, event.click_count, event.modifiers.shift);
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
                        measure_prefix(window, &text[range.start..caret], &mono, theme)
                    });
                    let segment = selection_segment(document, line, window, &mono, theme, &frame);
                    line_row(
                        theme,
                        line,
                        &text[document.line_range(line)],
                        &mono,
                        gutter,
                        caret_x,
                        segment,
                    )
                }))
                .when(bottom_spacer > 0, |this| {
                    this.child(div().h(px(bottom_spacer as f32)))
                }),
        )
}

/// A selection band for one line, in text-area coordinates.
struct SelectionSegment {
    start: f32,
    end: f32,
    round_left: bool,
    round_right: bool,
}

fn line_row(
    theme: &Theme,
    line: usize,
    line_text: &str,
    mono: &SharedString,
    gutter_width: f32,
    caret_x: Option<Pixels>,
    segment: Option<SelectionSegment>,
) -> impl IntoElement {
    h_flex()
        .relative()
        .h(px(LINE_HEIGHT))
        .items_center()
        .when_some(segment, |this, segment| {
            this.child(
                div()
                    .absolute()
                    .left(px(gutter_width + segment.start))
                    .top_0()
                    .w(px((segment.end - segment.start).max(2.0)))
                    .h(px(LINE_HEIGHT))
                    .when(segment.round_left, |this| this.rounded_l(px(3.0)))
                    .when(segment.round_right, |this| this.rounded_r(px(3.0)))
                    .bg(theme.list_active),
            )
        })
        .child(
            div()
                .flex_shrink_0()
                .w(px(gutter_width))
                .pr(px(8.0))
                .text_right()
                .font_family(mono.clone())
                .text_size(px(FONT_SIZE))
                .line_height(px(LINE_HEIGHT))
                .text_color(
                    theme
                        .highlight_theme
                        .style
                        .editor_line_number
                        .unwrap_or(theme.muted_foreground),
                )
                .child(SharedString::from((line + 1).to_string())),
        )
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .h(px(LINE_HEIGHT))
                .whitespace_nowrap()
                .font_family(mono.clone())
                .text_size(px(FONT_SIZE))
                .line_height(px(LINE_HEIGHT))
                .text_color(
                    theme
                        .highlight_theme
                        .style
                        .editor_foreground
                        .unwrap_or(theme.foreground),
                )
                .when(!line_text.is_empty(), |this| {
                    this.child(SharedString::from(line_text.to_string()))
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

/// Compute the selection band for one line.
///
/// Fully selected lines extend one space past their text to cover the
/// newline, so consecutive rows touch and the selection reads as one shape.
/// Only the first and last rows of the selection get rounded outer corners.
fn selection_segment(
    document: &Document,
    line: usize,
    window: &Window,
    mono: &SharedString,
    theme: &Theme,
    frame: &FrameInfo,
) -> Option<SelectionSegment> {
    let selection = frame.selection.clone();
    if selection.is_empty() {
        return None;
    }

    let range = document.line_range(line);
    let line_start = range.start;
    let line_end = range.end;
    let text = document.text();

    let covers_start = selection.start <= line_start;
    let includes_newline = selection.end > line_end;

    if selection.end < line_start || (selection.start > line_end) {
        return None;
    }

    let start_x = if covers_start {
        0.0
    } else {
        f32::from(measure_prefix(
            window,
            &text[line_start..selection.start],
            mono,
            theme,
        ))
    };
    let end_x = if includes_newline {
        f32::from(measure_prefix(
            window,
            &text[line_start..line_end],
            mono,
            theme,
        )) + frame.space_width
    } else {
        f32::from(measure_prefix(
            window,
            &text[line_start..selection.end.min(line_end)],
            mono,
            theme,
        ))
    };

    if end_x <= start_x {
        return None;
    }

    Some(SelectionSegment {
        start: start_x,
        end: end_x,
        round_left: line == frame.selection_start_line,
        round_right: line == frame.selection_end_line,
    })
}

fn gutter_width(line_count: usize) -> f32 {
    let digits = line_count.max(1).to_string().len();
    14.0 + digits as f32 * 7.0
}

fn text_run(len: usize, mono: &SharedString, theme: &Theme) -> TextRun {
    TextRun {
        len,
        font: Font {
            family: mono.clone(),
            ..Default::default()
        },
        color: theme.foreground,
        background_color: None,
        underline: None,
        strikethrough: None,
    }
}

fn measure_prefix(window: &Window, prefix: &str, mono: &SharedString, theme: &Theme) -> Pixels {
    if prefix.is_empty() {
        return px(0.0);
    }

    let shaped = window.text_system().shape_line(
        SharedString::from(prefix.to_string()),
        px(FONT_SIZE),
        &[text_run(prefix.len(), mono, theme)],
        None,
    );

    shaped.x_for_index(prefix.len())
}

fn index_for_x(
    window: &Window,
    text: &str,
    mono: &SharedString,
    theme: &Theme,
    x: Pixels,
) -> usize {
    if text.is_empty() {
        return 0;
    }

    let shaped = window.text_system().shape_line(
        SharedString::from(text.to_string()),
        px(FONT_SIZE),
        &[text_run(text.len(), mono, theme)],
        None,
    );

    shaped.closest_index_for_x(x)
}

fn hit_test(
    window: &Window,
    cx: &App,
    origin: Point<Pixels>,
    position: Point<Pixels>,
    mono: &SharedString,
    gutter: f32,
) -> Option<Offset> {
    let workspace = cx.global::<Workspace>();
    let document = workspace.editor.active_document()?;
    let theme = cx.theme();

    let local_y = f32::from(position.y - origin.y);
    let line = (local_y / LINE_HEIGHT).floor().max(0.0) as usize;
    let line = line.min(document.line_count().saturating_sub(1));
    let range = document.line_range(line);
    let line_text = &document.text()[range.clone()];

    let local_x = f32::from(position.x - origin.x) - gutter;
    let index = index_for_x(window, line_text, mono, theme, px(local_x.max(0.0)));

    Some(Offset::new(range.start + index))
}
