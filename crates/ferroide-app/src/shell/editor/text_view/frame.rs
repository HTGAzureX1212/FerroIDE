//! Per-frame text metrics shared by every row.
//!
//! Computing these once avoids a line-index lookup per line (the caret line
//! used to be recomputed for every row) and repeated selection shaping.

use std::ops::Range;

use ferroide_editor::{Document, Offset};
use gpui_kit::{SharedString, Window, component::Theme};

use super::shaping::measure_prefix;

/// Values shared by every line in one frame.
///
/// Computing these once avoids a line-index lookup per line (the caret line
/// used to be recomputed for every row) and repeated selection shaping.
pub struct FrameInfo {
    pub selection: Range<usize>,
    pub selection_start_line: usize,
    pub selection_end_line: usize,
    pub caret_line: usize,
    pub caret: Offset,
    pub space_width: f32,
    pub metrics: crate::workspace::EditorMetrics,
}

impl FrameInfo {
    pub fn new(
        document: &Document,
        window: &Window,
        mono: &SharedString,
        metrics: crate::workspace::EditorMetrics,
        theme: &Theme,
    ) -> Self {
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
            space_width: f32::from(measure_prefix(window, " ", mono, metrics, theme)),
            metrics,
        }
    }
}
