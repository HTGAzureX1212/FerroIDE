//! Main window shell.

pub mod activity_bar;
pub mod bottom_panel;
pub mod breadcrumb_menu;
pub mod breadcrumbs;
pub mod editor;
pub mod project_menu;
pub mod project_panel;
pub mod status_bar;
pub mod title_bar;
pub mod tool_window;

use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, Window,
    base::{h_resizable, v_resizable},
    component::{ActiveTheme, h_flex, resizable_panel, v_flex},
    div,
    prelude::FluentBuilder,
    px,
};

use crate::workspace::Workspace;

/// The main FerroIDE window shell.
pub struct MainWindow;

impl Render for MainWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !cx.global::<Workspace>().close_guard_installed {
            cx.global_mut::<Workspace>().close_guard_installed = true;
            window.on_window_should_close(cx, |window, cx| {
                if cx.global::<Workspace>().editor.has_dirty()
                    && crate::settings::get(cx).confirm_on_close
                {
                    cx.global_mut::<Workspace>().pending_close =
                        Some(crate::workspace::PendingClose::Window);
                    cx.refresh_windows();
                    false
                } else {
                    crate::session::save(cx, window);
                    true
                }
            });
        }

        let theme = cx.theme();
        let workspace = cx.global::<Workspace>();

        v_flex()
            .relative()
            .size_full()
            .bg(theme.tokens.title_bar)
            .text_color(theme.foreground)
            .child(title_bar::render(theme, workspace))
            .when(
                workspace.project.is_none() && !workspace.project_loading,
                |this| this.child(crate::windows::welcome::render(theme, workspace)),
            )
            .when(
                workspace.project.is_some() || workspace.project_loading,
                |this| {
                    this.child(
                        h_flex()
                            .flex_1()
                            .w_full()
                            .min_h_0()
                            .items_stretch()
                            .child(activity_bar::render_left(theme, workspace))
                            .child(
                                // The bottom dock spans between the activity bars,
                                // sharing a vertical split with the work area.
                                div().flex_1().h_full().min_w_0().child(
                                    v_resizable("shell-vertical")
                                        .child(
                                            resizable_panel().child(
                                                h_resizable("shell-main")
                                                    .child(
                                                        resizable_panel()
                                                            .size(px(300.0))
                                                            .size_range(px(200.0)..px(520.0))
                                                            .flex_none()
                                                            .visible(workspace.sidebar_visible)
                                                            .child(tool_window::render(
                                                                theme, workspace,
                                                            )),
                                                    )
                                                    .child(resizable_panel().child(
                                                        editor::render(theme, workspace, window),
                                                    )),
                                            ),
                                        )
                                        .child(
                                            resizable_panel()
                                                .size(px(200.0))
                                                .size_range(px(80.0)..px(400.0))
                                                .flex_none()
                                                .visible(workspace.bottom_visible)
                                                .child(bottom_panel::render(theme, workspace)),
                                        ),
                                ),
                            )
                            .child(activity_bar::render_right(theme)),
                    )
                    .child(status_bar::render(theme, workspace))
                },
            )
            .when(workspace.project_menu_open, |this| {
                this.child(project_menu::render(theme, workspace))
            })
            .when(workspace.breadcrumb_menu.is_some(), |this| {
                this.child(breadcrumb_menu::render(theme, workspace))
            })
    }
}

/// Shorten a path for display, using `~` for the home directory.
pub fn display_path(path: &std::path::Path) -> String {
    if let Some(home) = dirs::home_dir()
        && let Ok(relative) = path.strip_prefix(&home)
    {
        if relative.as_os_str().is_empty() {
            return "~".to_string();
        }
        return format!("~/{}", relative.display());
    }

    path.display().to_string()
}
