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

use std::{cell::Cell, rc::Rc};

use ferroide_editor::Document;
use gpui_kit::{
    Hsla, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels, Point, ScrollHandle,
    SharedString, StatefulInteractiveElement, Styled, Window,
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
use crate::workspace::{self, Workspace};

pub const LINE_HEIGHT: f32 = 20.0;
pub const FONT_SIZE: f32 = 13.0;
pub const TOP_PADDING: f32 = 6.0;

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

    let first =
        (((scroll_y - TOP_PADDING).max(0.0) / LINE_HEIGHT).floor() as usize).min(line_count - 1);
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
    let editor_background = theme
        .highlight_theme
        .style
        .editor_background
        .unwrap_or(theme.background);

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
                                measure_prefix(window, &text[range.start..caret], &mono, theme)
                            });
                            let segment =
                                selection_segment(document, line, window, &mono, theme, &frame);
                            line_row(
                                theme,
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
                ),
        )
        .child(gutter_column(
            theme,
            editor_background,
            &mono,
            gutter,
            start,
            end,
            scroll_y,
        ))
}

/// Fixed, opaque line-number column.
///
/// It sits above the scrolling text, so horizontally scrolled lines are
/// clipped under it instead of painting over the numbers, and its right edge
/// is the single separator between the gutter and the code.
fn gutter_column(
    theme: &Theme,
    editor_background: Hsla,
    mono: &SharedString,
    gutter_width: f32,
    first: usize,
    last: usize,
    scroll_y: f32,
) -> impl IntoElement {
    // `last` is exclusive: the final rendered row has index `last - 1`.
    let numbers = ((first + 1)..=last)
        .map(|number| number.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    let top = TOP_PADDING + first as f32 * LINE_HEIGHT - scroll_y;

    div()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .w(px(gutter_width))
        .bg(editor_background)
        .border_r_1()
        .border_color(theme.border)
        .overflow_hidden()
        .child(
            div()
                .absolute()
                .top(px(top))
                .left_0()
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
                .child(SharedString::from(numbers)),
        )
}

fn gutter_width(line_count: usize) -> f32 {
    let digits = line_count.max(1).to_string().len();
    14.0 + digits as f32 * 7.0
}
