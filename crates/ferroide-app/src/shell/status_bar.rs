//! Window status bar.

use ferroide_assets::icons::JbIcon;
use ferroide_ui::components::typography::LabelExt;
use gpui_kit::{
    Hsla, IntoElement, ParentElement, Styled,
    component::{Theme, h_flex, label::Label, status_bar::StatusBar},
    div,
    prelude::FluentBuilder,
    px,
};

use crate::{shell::breadcrumbs, workspace::Workspace};

/// Render the status bar.
pub fn render(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    let document = workspace.editor.active_document();

    let (line, column) = document
        .map(|document| {
            let position = document.cursor_position();
            (position.line + 1, position.column + 1)
        })
        .unwrap_or((1, 1));
    let language = document
        .and_then(|document| document.path())
        .map(|path| workspace.languages.language_for_path(path.as_path()))
        .map(|id| workspace.languages.name(id))
        .unwrap_or("Plain Text");

    StatusBar::new()
        .h(px(28.0))
        .px(px(10.0))
        .bg(theme.tokens.status_bar)
        .left(breadcrumbs::render(theme, workspace, document))
        .right(Label::caption(format!("Ln {line}, Col {column}"), theme))
        .right(lsp_indicator(theme, workspace))
        .right(problem_counts(theme, workspace))
        .right(Label::caption("UTF-8", theme))
        .right(Label::caption(language, theme))
}

/// Error and warning counts, hidden when there are none.
fn problem_counts(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    let (errors, warnings) = workspace.diagnostics.counts();

    h_flex()
        .gap(px(6.0))
        .items_center()
        .when(errors > 0, |this| {
            this.child(count_badge(JbIcon::Error, errors, theme.danger))
        })
        .when(warnings > 0, |this| {
            this.child(count_badge(JbIcon::Warning, warnings, theme.warning))
        })
}

fn count_badge(icon: JbIcon, count: usize, color: Hsla) -> impl IntoElement {
    h_flex()
        .gap(px(3.0))
        .items_center()
        .child(icon.img().w(px(12.0)).h(px(12.0)))
        .child(
            div()
                .text_size(px(11.0))
                .line_height(px(14.0))
                .text_color(color)
                .child(count.to_string()),
        )
}

/// Language server state: a dot and the language it serves.
fn lsp_indicator(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    use crate::workspace::LspStatus;

    let (color, label) = match &workspace.lsp_status {
        LspStatus::Idle => (theme.muted_foreground, "LSP".to_string()),
        LspStatus::Starting => (theme.warning, "LSP starting…".to_string()),
        LspStatus::Running => (theme.success, "LSP ready".to_string()),
        LspStatus::Failed(message) => (theme.danger, message.clone()),
    };

    h_flex()
        .gap(px(4.0))
        .items_center()
        .child(div().size(px(6.0)).rounded(px(3.0)).bg(color))
        .child(
            div()
                .max_w(px(160.0))
                .truncate()
                .text_size(px(11.0))
                .line_height(px(14.0))
                .text_color(theme.muted_foreground)
                .child(label),
        )
}
