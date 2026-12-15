//! Frameless window title bar.
//!
//! Minimal toolbar: the project name on the left and settings on the right.
//! The empty center is the window drag region.

use ferroide_assets::icons::JbIcon;
use gpui_kit::{
    AppContext, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled,
    component::{Theme, h_flex, tooltip::Tooltip},
    div,
    prelude::FluentBuilder,
    px,
};

use crate::{
    shell::project_menu::project_badge,
    workspace::{self, Workspace},
};

/// Render the main title bar.
pub fn render(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    let pad = if cfg!(target_os = "macos") {
        // Leave room for the traffic lights macOS draws for us.
        px(80.0)
    } else {
        px(12.0)
    };
    let project = workspace
        .project
        .as_ref()
        .map(|project| project.name().to_string());

    div()
        .id("main-titlebar")
        .h(px(44.0))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(4.0))
        .bg(theme.tokens.title_bar)
        .pl(pad)
        .pr(px(8.0))
        .when_some(project, |this, project| {
            this.child(
                h_flex()
                    .id("project-switcher")
                    .h(px(26.0))
                    .flex_shrink_0()
                    .gap(px(6.0))
                    .px(px(6.0))
                    .items_center()
                    .rounded(px(5.0))
                    .hover(|this| this.bg(theme.list_hover))
                    .on_click(|_, _, cx| workspace::toggle_project_menu(cx))
                    .child(project_badge(&project, 16.0))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .line_height(px(18.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.foreground)
                            .child(project),
                    )
                    .child(JbIcon::ChevronDown.img().w(px(12.0)).h(px(12.0))),
            )
        })
        .child(
            // The empty center is the window drag area.
            div()
                .flex_1()
                .h_full()
                .on_mouse_down(MouseButton::Left, |event, window, _| {
                    if event.click_count == 2 {
                        window.titlebar_double_click();
                    } else {
                        window.start_window_move();
                    }
                }),
        )
        .child(icon_button(
            "titlebar-settings",
            JbIcon::Settings,
            "Settings",
            theme,
        ))
}

fn icon_button(
    id: &'static str,
    icon: JbIcon,
    tooltip: &'static str,
    theme: &Theme,
) -> impl IntoElement {
    div()
        .id(id)
        .size(px(26.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .hover(|this| this.bg(theme.list_hover))
        .tooltip(move |_, cx| cx.new(|_| Tooltip::new(tooltip)).into())
        .child(icon.img().w(px(16.0)).h(px(16.0)))
}
