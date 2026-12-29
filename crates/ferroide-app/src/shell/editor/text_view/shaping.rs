//! Text shaping, measuring, and hit testing.

use ferroide_editor::Offset;
use gpui_kit::{
    App, Font, Pixels, Point, SharedString, TextRun, Window,
    component::{ActiveTheme, Theme},
    px,
};

use crate::workspace::{EditorMetrics, Workspace};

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

pub fn measure_prefix(
    window: &Window,
    prefix: &str,
    mono: &SharedString,
    metrics: EditorMetrics,
    theme: &Theme,
) -> Pixels {
    if prefix.is_empty() {
        return px(0.0);
    }

    let shaped = window.text_system().shape_line(
        SharedString::from(prefix.to_string()),
        px(metrics.font_size),
        &[text_run(prefix.len(), mono, theme)],
        None,
    );

    shaped.x_for_index(prefix.len())
}

pub fn index_for_x(
    window: &Window,
    text: &str,
    mono: &SharedString,
    metrics: EditorMetrics,
    theme: &Theme,
    x: Pixels,
) -> usize {
    if text.is_empty() {
        return 0;
    }

    let shaped = window.text_system().shape_line(
        SharedString::from(text.to_string()),
        px(metrics.font_size),
        &[text_run(text.len(), mono, theme)],
        None,
    );

    shaped.closest_index_for_x(x)
}

pub fn hit_test(
    window: &Window,
    cx: &App,
    origin: Point<Pixels>,
    position: Point<Pixels>,
    mono: &SharedString,
    gutter: f32,
) -> Option<Offset> {
    let metrics = cx.global::<Workspace>().editor_metrics;
    let workspace = cx.global::<Workspace>();
    let document = workspace.editor.active_document()?;
    let theme = cx.theme();

    let local_y = f32::from(position.y - origin.y);
    let line = (local_y / metrics.line_height).floor().max(0.0) as usize;
    let line = line.min(document.line_count().saturating_sub(1));
    let range = document.line_range(line);
    let line_text = &document.text()[range.clone()];

    let local_x = f32::from(position.x - origin.x) - gutter;
    let index = index_for_x(
        window,
        line_text,
        mono,
        metrics,
        theme,
        px(local_x.max(0.0)),
    );

    Some(Offset::new(range.start + index))
}
