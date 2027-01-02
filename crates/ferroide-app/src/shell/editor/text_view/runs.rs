//! Per-line decoration runs: syntax highlighting and find-match bands.

use std::ops::Range;

use ferroide_editor::Document;
use gpui_kit::{Font, HighlightStyle, Hsla, SharedString, TextRun, Window, component::Theme};

use super::shaping::measure_prefix;
use crate::workspace::FindState;

/// Find-match bands for one line, in text coordinates.
pub fn find_spans(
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
pub fn line_runs(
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
