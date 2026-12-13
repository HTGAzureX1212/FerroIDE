//! Window status bar.

use ferroide_ui::components::typography::LabelExt;
use gpui_kit::{
    IntoElement, Styled,
    component::{Theme, label::Label, status_bar::StatusBar},
    px,
};

use crate::workspace::Workspace;

/// Render the status bar.
pub fn render(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    let document = workspace.editor.active_document();
    let left = document
        .map(|document| document.title().to_string())
        .or_else(|| {
            workspace
                .project
                .as_ref()
                .map(|project| project.name().to_string())
        })
        .unwrap_or_else(|| "No project".to_string());

    let (line, column) = document
        .map(|document| {
            let position = document.cursor_position();
            (position.line + 1, position.column + 1)
        })
        .unwrap_or((1, 1));
    let language = document
        .map(|document| document.language().label())
        .unwrap_or("Plain Text");

    StatusBar::new()
        .h(px(28.0))
        .px(px(10.0))
        .bg(theme.tokens.status_bar)
        .left(Label::caption(left, theme))
        .right(Label::caption(format!("Ln {line}, Col {column}"), theme))
        .right(Label::caption("UTF-8", theme))
        .right(Label::caption(language, theme))
}
