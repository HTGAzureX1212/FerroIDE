//! Project dropdown anchored under the title bar's project switcher.

use std::path::Path;

use gpui_kit::{
    App, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled,
    component::{Theme, h_flex, v_flex},
    div,
    prelude::FluentBuilder,
    px, rgb,
};

use crate::{
    shell::display_path,
    workspace::{self, Workspace},
};

const MENU_WIDTH: f32 = 340.0;
const MENU_TOP: f32 = 44.0;

/// Render the dropdown and its click-catching backdrop.
pub fn render(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    let left = if cfg!(target_os = "macos") {
        // Align with the project switcher, after the traffic lights.
        80.0
    } else {
        12.0
    };

    div()
        .absolute()
        .inset_0()
        .child(
            // Any click outside the menu closes it.
            div()
                .id("project-menu-backdrop")
                .absolute()
                .inset_0()
                .on_click(|_, _, cx| workspace::close_project_menu(cx)),
        )
        .child(
            v_flex()
                .absolute()
                .top(px(MENU_TOP))
                .left(px(left))
                .w(px(MENU_WIDTH))
                .p(px(4.0))
                .gap(px(1.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(theme.border)
                .bg(theme.popover)
                .text_color(theme.popover_foreground)
                .shadow_lg()
                // Own the pointer over the menu: clicks stop here, and the
                // rows underneath (tree, activity bar) do not get hover.
                .occlude()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(action("project-new", "New Project…", theme, None))
                .child(action(
                    "project-open",
                    "Open…",
                    theme,
                    Some(workspace::open_folder),
                ))
                .child(action("project-clone", "Clone Repository…", theme, None))
                .child(section_label("Open Projects", theme))
                .children(workspace.project.as_ref().map(|project| {
                    project_entry(
                        theme,
                        "project-current",
                        project.name().into(),
                        project.root().as_path(),
                        true,
                        None,
                    )
                }))
                .child(section_label("Recent Projects", theme))
                .children(
                    workspace
                        .recent_projects
                        .iter()
                        .enumerate()
                        .map(|(index, path)| {
                            let name = path
                                .file_name()
                                .map(|name| name.to_string_lossy().into_owned())
                                .unwrap_or_else(|| path.display().to_string());
                            let open = path.clone();
                            project_entry(
                                theme,
                                format!("project-recent-{index}"),
                                name.into(),
                                path,
                                false,
                                Some(Box::new(move |cx: &mut App| {
                                    workspace::open_project_path(cx, open.clone())
                                })),
                            )
                        }),
                ),
        )
}

fn action(
    id: &'static str,
    label: &'static str,
    theme: &Theme,
    handler: Option<fn(&mut App)>,
) -> impl IntoElement {
    let enabled = handler.is_some();

    h_flex()
        .id(id)
        .h(px(26.0))
        .px(px(8.0))
        .items_center()
        .rounded(px(4.0))
        .text_size(px(12.5))
        .line_height(px(16.0))
        .text_color(if enabled {
            theme.popover_foreground
        } else {
            theme.muted_foreground
        })
        .when(enabled, |this| this.hover(|this| this.bg(theme.list_hover)))
        .when_some(handler, |this, handler| {
            this.on_click(move |_, _, cx| handler(cx))
        })
        .child(label)
}

fn section_label(title: &'static str, theme: &Theme) -> impl IntoElement {
    div()
        .px(px(8.0))
        .pt(px(8.0))
        .pb(px(2.0))
        .text_size(px(11.0))
        .line_height(px(14.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.muted_foreground)
        .child(title)
}

/// Click handler for a project entry.
type OpenProject = Box<dyn Fn(&mut App) + 'static>;

fn project_entry(
    theme: &Theme,
    id: impl Into<gpui_kit::ElementId>,
    name: gpui_kit::SharedString,
    path: &Path,
    active: bool,
    open: Option<OpenProject>,
) -> impl IntoElement {
    h_flex()
        .id(id)
        .w_full()
        .h(px(34.0))
        .px(px(6.0))
        .gap(px(8.0))
        .items_center()
        .rounded(px(4.0))
        .when(active, |this| this.bg(theme.list_active))
        .when(!active, |this| this.hover(|this| this.bg(theme.list_hover)))
        .when_some(open, |this, open| this.on_click(move |_, _, cx| open(cx)))
        .child(project_badge(name.as_ref(), 22.0))
        .child(
            v_flex()
                .min_w_0()
                .gap(px(1.0))
                .child(
                    div()
                        .text_size(px(12.5))
                        .line_height(px(16.0))
                        .text_color(if active {
                            theme.accent_foreground
                        } else {
                            theme.foreground
                        })
                        .child(name.clone()),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .line_height(px(14.0))
                        .truncate()
                        .text_color(if active {
                            theme.accent_foreground.opacity(0.72)
                        } else {
                            theme.muted_foreground
                        })
                        .child(display_path(path)),
                ),
        )
}

/// A rounded square with the project's initials, colored by name.
pub fn project_badge(name: &str, size: f32) -> impl IntoElement {
    const COLORS: [u32; 8] = [
        0x9C6ADE, 0xE06C9F, 0xE08A3C, 0xC9B458, 0x6BA368, 0x4BA3A3, 0x5B8DEF, 0x7B6FE0,
    ];

    let index = name.bytes().fold(0usize, |acc, byte| {
        acc.wrapping_mul(31).wrapping_add(byte as usize)
    }) % COLORS.len();

    div()
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .bg(rgb(COLORS[index]))
        .text_size(px(size * 0.4))
        .line_height(px(size))
        .font_weight(FontWeight::BOLD)
        .text_color(gpui_kit::white())
        .child(initials(name))
}

fn initials(name: &str) -> String {
    let mut capitals = name.chars().filter(|character| character.is_uppercase());
    let first = capitals.next().or_else(|| name.chars().next());
    let second = capitals.next();

    first
        .into_iter()
        .chain(second)
        .collect::<String>()
        .to_uppercase()
}
