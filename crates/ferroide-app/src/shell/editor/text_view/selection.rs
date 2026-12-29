//! Selection bands.
//!
//! Fully selected lines extend one space past their text to cover the
//! newline, so consecutive rows touch and the selection reads as one shape.
//! Only the first and last rows of the selection get rounded outer corners.

use ferroide_editor::Document;
use gpui_kit::{SharedString, Window, component::Theme};

use super::{frame::FrameInfo, shaping::measure_prefix};

/// A selection band for one line, in text-area coordinates.
pub struct SelectionSegment {
    pub start: f32,
    pub end: f32,
    pub round_left: bool,
    pub round_right: bool,
}

/// Compute the selection band for one line.
///
/// Fully selected lines extend one space past their text to cover the
/// newline, so consecutive rows touch and the selection reads as one shape.
/// Only the first and last rows of the selection get rounded outer corners.
pub(crate) fn selection_segment(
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
            frame.metrics,
            theme,
        ))
    };
    let end_x = if includes_newline {
        f32::from(measure_prefix(
            window,
            &text[line_start..line_end],
            mono,
            frame.metrics,
            theme,
        )) + frame.space_width
    } else {
        f32::from(measure_prefix(
            window,
            &text[line_start..selection.end.min(line_end)],
            mono,
            frame.metrics,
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
