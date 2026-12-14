//! Vertical activity bars on the left and right edges of the window.
//!
//! The left bar switches sidebar tool windows and toggles bottom tools. Items
//! use the JetBrains platform icons and show their label, like IntelliJ.

use ferroide_assets::icons::JbIcon;
use gpui_kit::{
    App, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    component::{Theme, v_flex},
    div,
    prelude::FluentBuilder,
    px,
};

use crate::workspace::{self, BottomTab, ToolWindow, Workspace};

const BAR_WIDTH: f32 = 46.0;

/// Render the left activity bar.
pub fn render_left(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    let tool_active = |tool: ToolWindow| workspace.sidebar_visible && workspace.active_tool == tool;
    let bottom_active = |tab: BottomTab| workspace.bottom_visible && workspace.bottom_tab == tab;

    v_flex()
        .h_full()
        .w(px(BAR_WIDTH))
        .items_center()
        .gap(px(2.0))
        .py(px(4.0))
        .bg(theme.tokens.title_bar)
        .child(tool_item(
            "activity-project",
            JbIcon::Project,
            "Project",
            tool_active(ToolWindow::Project),
            theme,
            |cx| workspace::select_tool(cx, ToolWindow::Project),
        ))
        .child(tool_item(
            "activity-search",
            JbIcon::Search,
            "Search",
            tool_active(ToolWindow::Search),
            theme,
            |cx| workspace::select_tool(cx, ToolWindow::Search),
        ))
        .child(tool_item(
            "activity-run",
            JbIcon::Run,
            "Run",
            tool_active(ToolWindow::Run),
            theme,
            |cx| workspace::select_tool(cx, ToolWindow::Run),
        ))
        .child(div().flex_1())
        .child(tool_item(
            "activity-problems",
            JbIcon::Problems,
            "Problems",
            bottom_active(BottomTab::Problems),
            theme,
            |cx| workspace::select_bottom_tool(cx, BottomTab::Problems),
        ))
        .child(tool_item(
            "activity-terminal",
            JbIcon::Terminal,
            "Terminal",
            bottom_active(BottomTab::Terminal),
            theme,
            |cx| workspace::select_bottom_tool(cx, BottomTab::Terminal),
        ))
}

/// Render the right activity bar.
pub fn render_right(theme: &Theme) -> impl IntoElement {
    v_flex().h_full().w(px(80.0)).bg(theme.tokens.title_bar)
}

fn tool_item(
    id: &'static str,
    icon: JbIcon,
    label: &'static str,
    active: bool,
    theme: &Theme,
    action: impl Fn(&mut App) + 'static,
) -> impl IntoElement {
    let color = if active {
        theme.accent_foreground
    } else {
        theme.muted_foreground
    };

    div()
        .id(id)
        .w(px(40.0))
        .h(px(40.0))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(2.0))
        .rounded(px(6.0))
        .when(active, |this| this.bg(theme.accent))
        .when(!active, |this| this.hover(|this| this.bg(theme.list_hover)))
        .on_click(move |_, _, cx| action(cx))
        .child(icon.img().w(px(16.0)).h(px(16.0)))
        .child(
            div()
                .text_size(px(9.0))
                .line_height(px(11.0))
                .text_color(color)
                .child(label),
        )
}
