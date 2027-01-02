//! Breadcrumb dropdown: the entries beside a breadcrumb segment.
//!
//! Opens above the status bar. Directories drill into themselves; files open
//! in the editor.

use ferroide_assets::{file_type::file_icon, icons::JbIcon};
use ferroide_project::ProjectNode;
use gpui_kit::{
    InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    component::{Theme, h_flex, v_flex},
    div,
    prelude::FluentBuilder,
    px,
};

use crate::workspace::{self, Workspace};

/// Render the dropdown when a breadcrumb segment is active.
pub fn render(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    let Some(root) = workspace.breadcrumb_menu.as_ref() else {
        return div().into_any_element();
    };

    let children: Vec<&ProjectNode> = workspace
        .project
        .as_ref()
        .and_then(|project| project.find(root))
        .map(|node| node.children.iter().collect())
        .unwrap_or_default();
    let current = workspace
        .editor
        .active_document()
        .and_then(|document| document.path())
        .cloned();

    div()
        .absolute()
        .inset_0()
        .child(
            div()
                .id("breadcrumb-menu-backdrop")
                .absolute()
                .inset_0()
                .on_click(|_, _, cx| workspace::close_breadcrumb_menu(cx)),
        )
        .child(
            v_flex()
                .id("breadcrumb-menu")
                .absolute()
                .bottom(px(28.0))
                .left(px(6.0))
                .w(px(320.0))
                .max_h(px(320.0))
                .overflow_y_scroll()
                .p(px(4.0))
                .rounded(px(6.0))
                .border_1()
                .border_color(theme.border)
                .bg(theme.popover)
                .shadow_lg()
                .occlude()
                .on_mouse_down(gpui_kit::MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation()
                })
                .when(children.is_empty(), |this| {
                    this.child(
                        div()
                            .px(px(8.0))
                            .py(px(4.0))
                            .text_size(px(11.5))
                            .text_color(theme.muted_foreground)
                            .child("Nothing here"),
                    )
                })
                .children(children.into_iter().map(|node| {
                    let active = current.as_ref() == Some(&node.path);
                    entry(theme, node, active)
                })),
        )
        .into_any_element()
}

fn entry(theme: &Theme, node: &ProjectNode, active: bool) -> impl IntoElement {
    let path = node.path.clone();
    let is_dir = node.is_dir();

    h_flex()
        .id(node.path.shared_path())
        .h(px(24.0))
        .flex_shrink_0()
        .gap(px(6.0))
        .px(px(6.0))
        .items_center()
        .rounded(px(4.0))
        .when(active, |this| this.bg(theme.list_active))
        .when(!active, |this| this.hover(|this| this.bg(theme.list_hover)))
        .on_click(move |_, _, cx| workspace::breadcrumb_select(cx, path.clone(), is_dir))
        .child(if is_dir {
            JbIcon::Folder
                .img()
                .w(px(14.0))
                .h(px(14.0))
                .into_any_element()
        } else {
            file_icon(node.path.extension())
                .img()
                .w(px(14.0))
                .h(px(14.0))
                .into_any_element()
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(12.0))
                .line_height(px(16.0))
                .text_color(if active {
                    theme.accent_foreground
                } else {
                    theme.sidebar_foreground
                })
                .child(node.name.to_string()),
        )
        .when(is_dir, |this| {
            this.child(JbIcon::ChevronRight.img().w(px(10.0)).h(px(10.0)))
        })
}
