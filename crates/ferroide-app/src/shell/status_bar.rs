//! Window status bar.

use ferroide_assets::{file_type::file_icon, icons::JbIcon};
use ferroide_editor::Document;
use ferroide_ui::components::typography::LabelExt;
use gpui_kit::{
    AnyElement, ElementId, Hsla, Img, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled,
    component::{Theme, h_flex, label::Label, status_bar::StatusBar},
    div,
    prelude::FluentBuilder,
    px,
};

use crate::workspace::{self, Workspace};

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
        .left(breadcrumbs(theme, workspace, document))
        .right(Label::caption(format!("Ln {line}, Col {column}"), theme))
        .right(lsp_indicator(theme, workspace))
        .right(problem_counts(theme, workspace))
        .right(Label::caption("UTF-8", theme))
        .right(Label::caption(language, theme))
}

/// Project-relative path to the active file, e.g.
/// `FerroIDE > crates > ferroide-app > src > about.rs`.
///
/// Every segment opens a dropdown of its siblings.
fn breadcrumbs(
    theme: &Theme,
    workspace: &Workspace,
    document: Option<&Document>,
) -> impl IntoElement {
    let mut items: Vec<AnyElement> = Vec::new();
    let path = document.and_then(Document::path).map(|path| path.as_path());
    let relative = path.and_then(|path| {
        workspace
            .project
            .as_ref()
            .and_then(|project| path.strip_prefix(project.root().as_path()).ok())
    });

    match (workspace.project.as_ref(), relative, document) {
        (Some(project), Some(relative), _) => {
            let root = project.root().clone();
            items.push(
                segment(
                    0,
                    root.clone(),
                    true,
                    project.name(),
                    false,
                    Some(JbIcon::Project.img()),
                    theme,
                )
                .into_any_element(),
            );

            let components: Vec<_> = relative
                .components()
                .filter_map(|component| match component {
                    std::path::Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
                    _ => None,
                })
                .collect();
            let last = components.len().saturating_sub(1);
            let mut accumulated = root;

            for (index, name) in components.iter().enumerate() {
                accumulated = accumulated.join(name.as_str()).expect("child path");
                let is_dir = index != last;
                let icon = if is_dir {
                    None
                } else {
                    Some(file_icon(relative.extension()).img())
                };

                items.push(separator().into_any_element());
                items.push(
                    segment(
                        index + 1,
                        accumulated.clone(),
                        is_dir,
                        name,
                        !is_dir,
                        icon,
                        theme,
                    )
                    .into_any_element(),
                );
            }
        }
        (Some(project), None, _) => {
            items.push(
                segment(
                    0,
                    project.root().clone(),
                    true,
                    project.name(),
                    false,
                    Some(JbIcon::Project.img()),
                    theme,
                )
                .into_any_element(),
            );
        }
        (None, _, Some(document)) => {
            let extension = document.path().and_then(|path| path.extension());
            items.push(icon_crumb(file_icon(extension).img(), 14.0).into_any_element());
            items.push(text_crumb(document.title(), theme.foreground, true).into_any_element());
        }
        (None, _, None) => {
            items.push(text_crumb("No project", theme.muted_foreground, false).into_any_element());
        }
    }

    h_flex()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .items_center()
        .gap(px(2.0))
        .children(items)
}

/// One clickable breadcrumb segment.
fn segment(
    index: usize,
    path: ferroide_vfs::VfsPath,
    is_dir: bool,
    name: &str,
    strong: bool,
    icon: Option<Img>,
    theme: &Theme,
) -> impl IntoElement {
    let menu_root = if is_dir {
        path.clone()
    } else {
        path.parent().unwrap_or_else(|| path.clone())
    };

    h_flex()
        .id(ElementId::named_usize("breadcrumb", index))
        .min_w_0()
        .gap(px(4.0))
        .items_center()
        .px(px(3.0))
        .rounded(px(3.0))
        .hover(|this| this.bg(theme.list_hover))
        .on_click(move |_, _, cx| workspace::open_breadcrumb_menu(cx, menu_root.clone()))
        .children(icon.map(|icon| icon_crumb(icon, 14.0)))
        .child(text_crumb(
            name,
            if strong {
                theme.foreground
            } else {
                theme.muted_foreground
            },
            strong,
        ))
}

fn icon_crumb(icon: gpui_kit::Img, size: f32) -> impl IntoElement {
    icon.w(px(size)).h(px(size)).flex_shrink_0()
}

fn separator() -> impl IntoElement {
    JbIcon::ChevronRight
        .img()
        .w(px(10.0))
        .h(px(10.0))
        .flex_shrink_0()
}

fn text_crumb(text: &str, color: Hsla, strong: bool) -> impl IntoElement {
    div()
        .min_w_0()
        .truncate()
        .text_size(px(11.5))
        .line_height(px(16.0))
        .when(strong, |this| {
            this.font_weight(gpui_kit::FontWeight::MEDIUM)
        })
        .text_color(color)
        .child(text.to_string())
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
