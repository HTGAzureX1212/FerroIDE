//! Sidebar tool windows.
//!
//! Selects which tool window the sidebar shows. Only Project has content so
//! far; the others render a placeholder until their features exist.

use ferroide_assets::icons::JbIcon;
use gpui_kit::{
    FontWeight, IntoElement, ParentElement, Styled,
    component::{Theme, h_flex, v_flex},
    div, px,
};

use crate::{
    shell::project_panel,
    workspace::{ToolWindow, Workspace},
};

/// Render the active sidebar tool window.
pub fn render(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    match workspace.active_tool {
        ToolWindow::Project => project_panel::render(theme, workspace).into_any_element(),
        tool => placeholder(theme, tool).into_any_element(),
    }
}

fn placeholder(theme: &Theme, tool: ToolWindow) -> impl IntoElement {
    let icon = match tool {
        ToolWindow::Project => JbIcon::Project,
        ToolWindow::Search => JbIcon::Search,
        ToolWindow::Run => JbIcon::Run,
    };

    v_flex().size_full().p(px(2.0)).child(
        v_flex()
            .size_full()
            .bg(theme.sidebar)
            .rounded(px(8.0))
            .overflow_hidden()
            .child(
                h_flex()
                    .h(px(34.0))
                    .w_full()
                    .flex_shrink_0()
                    .items_center()
                    .gap(px(4.0))
                    .px(px(10.0))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .line_height(px(18.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.foreground)
                            .child(tool.title()),
                    )
                    .child(JbIcon::ChevronDown.img().w(px(12.0)).h(px(12.0))),
            )
            .child(
                v_flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap(px(7.0))
                    .p(px(18.0))
                    .child(icon.img().w(px(26.0)).h(px(26.0)))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .line_height(px(17.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.sidebar_foreground)
                            .child(format!("No {} content yet", tool.title().to_lowercase())),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .line_height(px(16.0))
                            .text_color(theme.muted_foreground)
                            .child("This tool window is a placeholder."),
                    ),
            ),
    )
}
