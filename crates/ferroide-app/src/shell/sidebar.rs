//! Project tool window and file tree.

use std::{path::Path, sync::Arc};

use ferroide_project::{Project, VisibleEntry};
use gpui_kit::{
    AnyElement, Hsla, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled,
    assets::IconName,
    component::{Icon, Sizable, Theme, h_flex, v_flex},
    div,
    prelude::FluentBuilder,
    px, rgb,
};

use crate::workspace::{self, Workspace};

/// Render the project tool window.
pub fn render(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    let mut rows = Vec::new();

    if let Some(project) = &workspace.project {
        for entry in project.visible_entries() {
            rows.push(tree_row(theme, project, entry).into_any_element());
        }
    } else if workspace.project_loading {
        rows.push(placeholder("Opening folder…", theme));
    } else if let Some(error) = &workspace.project_error {
        rows.push(placeholder(error, theme));
    }

    v_flex().size_full().p(px(2.0)).child(
        v_flex()
            .size_full()
            .bg(theme.sidebar)
            .border_1()
            .border_color(theme.border)
            .rounded(px(8.0))
            .overflow_hidden()
            .child(
                div()
                    .id("project-tree")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_y_scroll()
                    .py(px(2.0))
                    .children(rows),
            ),
    )
}

fn tree_row(theme: &Theme, project: &Project, entry: VisibleEntry<'_>) -> impl IntoElement {
    let node = entry.node;
    let selected = project.selected() == Some(&node.path);
    let expanded = project.is_expanded(&node.path);
    let path = node.path.clone();
    let is_dir = node.is_dir();

    let foreground = if selected {
        theme.accent_foreground
    } else {
        theme.sidebar_foreground
    };

    let (icon, icon_color) = if is_dir {
        (
            if expanded {
                IconName::FolderOpen
            } else {
                IconName::Folder
            },
            theme.muted_foreground,
        )
    } else {
        file_icon(&node.name, theme)
    };
    let icon_color = if selected {
        theme.accent_foreground
    } else {
        icon_color
    };

    h_flex()
        .id(Arc::<Path>::from(node.path.as_path()))
        .h(px(22.0))
        .w_full()
        .flex_shrink_0()
        .gap(px(4.0))
        .pl(px(6.0 + entry.depth as f32 * 12.0))
        .pr(px(8.0))
        .when(selected, |this| this.bg(theme.list_active))
        .when(!selected, |this| {
            this.hover(|this| this.bg(theme.list_hover))
        })
        .on_click(move |_, _, cx| {
            if is_dir {
                workspace::toggle_project_dir(cx, &path);
            } else {
                workspace::select_project_file(cx, &path);
            }
        })
        .child(if is_dir {
            Icon::new(if expanded {
                IconName::ChevronDown
            } else {
                IconName::ChevronRight
            })
            .with_size(px(12.0))
            .text_color(foreground)
            .flex_shrink_0()
            .into_any_element()
        } else {
            div().w(px(12.0)).flex_shrink_0().into_any_element()
        })
        .child(
            Icon::new(icon)
                .with_size(px(14.0))
                .text_color(icon_color)
                .flex_shrink_0(),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(12.5))
                .line_height(px(16.0))
                .text_color(foreground)
                .child(node.name.clone()),
        )
}

fn placeholder(text: &str, theme: &Theme) -> AnyElement {
    div()
        .p(px(10.0))
        .text_size(px(12.5))
        .line_height(px(17.0))
        .text_color(theme.muted_foreground)
        .child(text.to_string())
        .into_any_element()
}

fn file_icon(name: &str, theme: &Theme) -> (IconName, Hsla) {
    let lower = name.to_lowercase();
    let extension = lower.rsplit_once('.').map(|(_, extension)| extension);

    match (lower.as_str(), extension) {
        ("cargo.toml", _) => (IconName::Package, rgb(0xE06C75).into()),
        ("cargo.lock", _) => (IconName::Lock, rgb(0xB0B3BA).into()),
        (".gitignore", _) | ("rustfmt.toml", _) => (IconName::Settings, rgb(0xB0B3BA).into()),
        (_, Some("rs")) => (IconName::FileCode, rgb(0xE0A370).into()),
        (_, Some("toml")) => (IconName::FileCog, rgb(0xE06C75).into()),
        (_, Some("yml" | "yaml")) => (IconName::FileText, rgb(0x6CA0DC).into()),
        (_, Some("md")) => (IconName::FileText, rgb(0x6CA0DC).into()),
        (_, Some("json")) => (IconName::FileCode, rgb(0xD8B45A).into()),
        _ => (IconName::File, theme.muted_foreground),
    }
}
