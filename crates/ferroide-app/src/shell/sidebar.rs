//! Project tool window and file tree.

use std::path::Path;

use ferroide_project::{Project, VisibleEntry};
use gpui_kit::{
    App, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled,
    component::{
        Sizable, Theme,
        button::{Button, ButtonVariants},
        h_flex, v_flex,
    },
    div,
    prelude::FluentBuilder,
    px,
};

use crate::{
    shell::icons::JbIcon,
    workspace::{self, Workspace},
};

const ROW_HEIGHT: f32 = 24.0;
const INDENT: f32 = 14.0;

/// Render the project tool window.
pub fn render(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    v_flex().size_full().p(px(2.0)).child(
        v_flex()
            .size_full()
            .bg(theme.sidebar)
            .rounded(px(8.0))
            .overflow_hidden()
            .child(header(theme))
            .child(body(theme, workspace)),
    )
}

fn header(theme: &Theme) -> impl IntoElement {
    h_flex()
        .h(px(34.0))
        .w_full()
        .flex_shrink_0()
        .items_center()
        .gap(px(1.0))
        .px(px(8.0))
        .child(
            h_flex()
                .gap(px(4.0))
                .items_center()
                .child(
                    div()
                        .text_size(px(13.0))
                        .line_height(px(18.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.foreground)
                        .child("Project"),
                )
                .child(
                    JbIcon::ChevronDown
                        .icon()
                        .with_size(px(12.0))
                        .text_color(theme.muted_foreground),
                ),
        )
        .child(div().flex_1())
        .child(header_button(
            "project-collapse-all",
            JbIcon::CollapseAll,
            "Collapse All",
            theme,
            Some(workspace::collapse_project),
        ))
        .child(header_button(
            "project-hide",
            JbIcon::Hide,
            "Hide Tool Window",
            theme,
            Some(workspace::toggle_sidebar),
        ))
}

fn header_button(
    id: &'static str,
    icon: JbIcon,
    tooltip: &'static str,
    theme: &Theme,
    action: Option<fn(&mut App)>,
) -> impl IntoElement {
    let button = Button::new(id)
        .ghost()
        .with_size(px(22.0))
        .icon(
            icon.icon()
                .with_size(px(14.0))
                .text_color(theme.muted_foreground),
        )
        .tooltip(tooltip);

    match action {
        Some(action) => button
            .on_click(move |_, _, cx| action(cx))
            .into_any_element(),
        None => button.into_any_element(),
    }
}

fn body(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    if let Some(project) = &workspace.project {
        div()
            .id("project-tree")
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .py(px(4.0))
            .children(
                project
                    .visible_entries()
                    .map(|entry| tree_row(theme, project, entry, &workspace.editor_focus)),
            )
            .into_any_element()
    } else if workspace.project_loading {
        state(JbIcon::Project, "Opening folder…", None, theme).into_any_element()
    } else if let Some(error) = &workspace.project_error {
        state(
            JbIcon::Error,
            "Could not open folder",
            Some(error.as_str()),
            theme,
        )
        .into_any_element()
    } else {
        state(
            JbIcon::Project,
            "No folder opened",
            Some("Open a folder with ⌘O"),
            theme,
        )
        .into_any_element()
    }
}

fn state(icon: JbIcon, title: &str, detail: Option<&str>, theme: &Theme) -> impl IntoElement {
    v_flex()
        .size_full()
        .items_center()
        .justify_center()
        .gap(px(7.0))
        .p(px(18.0))
        .child(icon.icon().with_size(px(26.0)))
        .child(
            div()
                .text_size(px(12.5))
                .line_height(px(17.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.sidebar_foreground)
                .child(title.to_string()),
        )
        .children(detail.map(|detail| {
            div()
                .max_w(px(220.0))
                .text_center()
                .text_size(px(11.5))
                .line_height(px(16.0))
                .text_color(theme.muted_foreground)
                .child(detail.to_string())
        }))
}

fn tree_row(
    theme: &Theme,
    project: &Project,
    entry: VisibleEntry<'_>,
    editor_focus: &gpui_kit::FocusHandle,
) -> impl IntoElement {
    let node = entry.node;
    let selected = project.selected() == Some(&node.path);
    let expanded = project.is_expanded(&node.path);
    let is_dir = node.is_dir();
    let is_root = entry.depth == 0;
    let path = node.path.clone();
    let editor_focus = editor_focus.clone();

    let foreground = if selected {
        theme.accent_foreground
    } else {
        theme.sidebar_foreground
    };

    let icon = if is_dir {
        JbIcon::Folder
    } else {
        crate::shell::file_icon::file_icon(node.name.as_ref(), node.path.extension())
    };

    let shows_chevron = is_dir && (!node.pruned || !node.children.is_empty());

    h_flex()
        .id(node.path.shared_path())
        .h(px(ROW_HEIGHT))
        .w_full()
        .flex_shrink_0()
        .mx(px(4.0))
        .rounded(px(4.0))
        .gap(px(5.0))
        .pr(px(6.0))
        .pl(px(4.0 + entry.depth as f32 * INDENT))
        .when(node.pruned, |this| this.bg(theme.warning.opacity(0.22)))
        .when(selected, |this| this.bg(theme.list_active))
        .when(!selected, |this| {
            this.hover(|this| this.bg(theme.list_hover))
        })
        .on_click(move |_, window, cx| {
            if is_dir {
                workspace::toggle_project_dir(cx, &path);
            } else {
                workspace::open_project_file(cx, &path);
                window.focus(&editor_focus, cx);
            }
        })
        .child(if shows_chevron {
            (if expanded {
                JbIcon::ChevronDown
            } else {
                JbIcon::ChevronRight
            })
            .icon()
            .with_size(px(12.0))
            .flex_shrink_0()
            .into_any_element()
        } else {
            div().w(px(12.0)).flex_shrink_0().into_any_element()
        })
        .child(icon.icon().with_size(px(16.0)).flex_shrink_0())
        .child(
            div()
                .flex_shrink_0()
                .truncate()
                .text_size(px(12.5))
                .line_height(px(16.0))
                .font_weight(if is_root {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(foreground)
                .child(SharedString::from(node.name.clone())),
        )
        .when(is_root, |this| {
            this.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(11.5))
                    .line_height(px(16.0))
                    .text_color(if selected {
                        theme.accent_foreground.opacity(0.72)
                    } else {
                        theme.muted_foreground
                    })
                    .child(display_path(node.path.as_path())),
            )
        })
}

fn display_path(path: &Path) -> String {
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
