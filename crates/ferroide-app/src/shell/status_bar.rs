//! Window status bar.

use ferroide_assets::{file_type::file_icon, icons::JbIcon};
use ferroide_editor::Document;
use ferroide_ui::components::typography::LabelExt;
use gpui_kit::{
    AnyElement, Hsla, IntoElement, ParentElement, Styled,
    component::{Theme, h_flex, label::Label, status_bar::StatusBar},
    div,
    prelude::FluentBuilder,
    px,
};

use crate::workspace::Workspace;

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
        .right(Label::caption("UTF-8", theme))
        .right(Label::caption(language, theme))
}

/// Project-relative path to the active file, e.g.
/// `FerroIDE > crates > ferroide-app > src > about.rs`.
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
            items.push(icon_crumb(JbIcon::Project.img(), 14.0).into_any_element());
            items
                .push(text_crumb(project.name(), theme.muted_foreground, false).into_any_element());

            let components: Vec<_> = relative
                .components()
                .filter_map(|component| match component {
                    std::path::Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
                    _ => None,
                })
                .collect();
            let last = components.len().saturating_sub(1);

            for (index, name) in components.iter().enumerate() {
                items.push(separator().into_any_element());
                if index == last {
                    items.push(
                        icon_crumb(file_icon(relative.extension()).img(), 14.0).into_any_element(),
                    );
                    items.push(text_crumb(name, theme.foreground, true).into_any_element());
                } else {
                    items.push(text_crumb(name, theme.muted_foreground, false).into_any_element());
                }
            }
        }
        (Some(project), None, _) => {
            items.push(icon_crumb(JbIcon::Project.img(), 14.0).into_any_element());
            items
                .push(text_crumb(project.name(), theme.muted_foreground, false).into_any_element());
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
        .gap(px(4.0))
        .children(items)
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
