//! Editor pane: tabs, text view, keyboard handling, and close confirmation.

pub mod confirm;
pub mod find_bar;
pub mod highlight;
pub mod keys;
pub mod tabs;
pub mod text_view;

use ferroide_ui::components::typography::LabelExt;
use gpui_kit::{
    Hsla, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    Window,
    component::{Theme, label::Label, v_flex},
    div,
    prelude::FluentBuilder,
    px,
};

use crate::workspace::Workspace;

/// Render the editor area.
pub fn render(theme: &Theme, workspace: &Workspace, window: &Window) -> impl IntoElement {
    let editor_background = theme
        .highlight_theme
        .style
        .editor_background
        .unwrap_or(theme.background);
    let focus = workspace.editor_focus.clone();

    v_flex().size_full().p(px(2.0)).child(
        v_flex()
            .id("editor-pane")
            .relative()
            .track_focus(&workspace.editor_focus)
            .on_click(move |_, window, cx| window.focus(&focus, cx))
            .on_key_down(keys::handle_key)
            .size_full()
            .bg(editor_background)
            .rounded(px(8.0))
            .overflow_hidden()
            .when(!workspace.editor.is_empty(), |this| {
                this.child(tabs::tab_bar(
                    theme,
                    &workspace.editor,
                    editor_background,
                    workspace.hovered_tab,
                    &workspace.tab_scroll,
                ))
            })
            .when(workspace.find.open, |this| {
                this.child(find_bar::render(theme, workspace))
            })
            .child(body(theme, workspace, window))
            .when(workspace.pending_close.is_some(), |this| {
                this.child(confirm::confirm_overlay(theme, workspace))
            }),
    )
}

fn body(theme: &Theme, workspace: &Workspace, window: &Window) -> impl IntoElement {
    if workspace.editor.active_document().is_some() {
        text_view::text_view(theme, workspace, window).into_any_element()
    } else if let Some(error) = &workspace.editor_error {
        centered_message(
            "Could not open file",
            Some(error.as_str()),
            theme,
            theme.danger,
        )
        .into_any_element()
    } else {
        let spacing = theme.spacing_tokens();
        v_flex()
            .flex_1()
            .w_full()
            .items_center()
            .justify_center()
            .gap(spacing.sm)
            .child(Label::heading("Welcome to FerroIDE", theme))
            .child(Label::detail("Open a folder to get started.", theme))
            .into_any_element()
    }
}

fn centered_message(
    title: &str,
    detail: Option<&str>,
    theme: &Theme,
    title_color: Hsla,
) -> impl IntoElement {
    let spacing = theme.spacing_tokens();

    v_flex()
        .flex_1()
        .w_full()
        .items_center()
        .justify_center()
        .gap(spacing.xs)
        .p(spacing.lg)
        .child(
            div()
                .text_size(px(12.5))
                .line_height(px(17.0))
                .text_color(title_color)
                .child(title.to_string()),
        )
        .children(detail.map(|detail| {
            div()
                .max_w(px(420.0))
                .text_center()
                .text_size(px(11.5))
                .line_height(px(16.0))
                .text_color(theme.muted_foreground)
                .child(detail.to_string())
        }))
}
