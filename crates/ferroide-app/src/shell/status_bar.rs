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
    let project = if workspace.project_loading {
        "Opening folder…"
    } else if let Some(project) = &workspace.project {
        project.name()
    } else {
        "No project"
    };

    StatusBar::new()
        .h(px(28.0))
        .px(px(10.0))
        .bg(theme.tokens.status_bar)
        .border_t_1()
        .border_color(theme.tokens.status_bar_border)
        .left(Label::caption(project, theme))
        .right(Label::caption("Ln 1, Col 1", theme))
        .right(Label::caption("UTF-8", theme))
        .right(Label::caption("Rust", theme))
}
