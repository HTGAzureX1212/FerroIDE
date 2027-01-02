//! Editor tab strip.

use ferroide_assets::{file_type::file_icon, icons::JbIcon};
use ferroide_editor::{Document, DocumentId, EditorState};
use gpui_kit::{
    ElementId, Hsla, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled,
    component::{Theme, h_flex},
    div,
    prelude::FluentBuilder,
    px,
};

use crate::workspace;

/// Render the open-document tabs.
pub fn tab_bar(
    theme: &Theme,
    editor: &EditorState,
    editor_background: Hsla,
    hovered_tab: Option<DocumentId>,
    tab_scroll: &gpui_kit::ScrollHandle,
) -> impl IntoElement {
    h_flex()
        .id("editor-tabs")
        .h(px(36.0))
        .w_full()
        .flex_shrink_0()
        .min_w_0()
        .items_center()
        .gap(px(4.0))
        .px(px(6.0))
        .bg(editor_background)
        .overflow_x_scroll()
        .track_scroll(tab_scroll)
        .children(
            editor
                .tabs()
                .iter()
                .map(|tab| tab_item(theme, editor, tab.id(), hovered_tab)),
        )
}

fn tab_item(
    theme: &Theme,
    editor: &EditorState,
    id: DocumentId,
    hovered_tab: Option<DocumentId>,
) -> impl IntoElement {
    let active = editor.active_id() == Some(id);
    let hovered = hovered_tab == Some(id);
    let show_close = active || hovered;
    let document = editor.document(id);
    let dirty = document.is_some_and(Document::is_dirty);
    let title = document
        .map(|document| document.title().to_string())
        .unwrap_or_default();
    let icon = file_icon(
        document
            .and_then(|document| document.path())
            .and_then(|path| path.extension()),
    );

    h_flex()
        .id(ElementId::named_usize("editor-tab", id.get() as usize))
        .h(px(28.0))
        .max_w(px(220.0))
        .flex_shrink_0()
        .gap(px(6.0))
        .px(px(6.0))
        .items_center()
        .rounded(px(6.0))
        .text_size(px(12.0))
        .line_height(px(16.0))
        .when(active, |this| {
            this.bg(theme.list_active.blend(theme.primary.opacity(0.45)))
                .text_color(theme.foreground)
                .border_1()
                .border_color(theme.list_active_border.opacity(0.55))
        })
        .when(!active, |this| {
            this.text_color(theme.muted_foreground)
                .hover(|this| this.bg(theme.list_hover))
        })
        .on_hover(move |hovered, _, cx| {
            let workspace = cx.global_mut::<crate::workspace::Workspace>();
            let next = if *hovered {
                Some(id)
            } else if workspace.hovered_tab == Some(id) {
                None
            } else {
                workspace.hovered_tab
            };
            if workspace.hovered_tab != next {
                workspace.hovered_tab = next;
                cx.refresh_windows();
            }
        })
        .on_click(move |_, _, cx| workspace::activate_tab(cx, id))
        .child(icon.img().w(px(16.0)).h(px(16.0)).flex_shrink_0())
        .child(
            // Preview tabs are marked only by their transient behavior: no
            // italic face of the UI font is bundled, and requesting one
            // renders the title with missing glyphs.
            div().min_w_0().truncate().child(SharedString::from(title)),
        )
        .child(
            div()
                .id(ElementId::named_usize("tab-close", id.get() as usize))
                .w(px(16.0))
                .h(px(16.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.0))
                .when(show_close, |this| {
                    this.hover(|this| this.bg(theme.button))
                        .on_click(move |_, _, cx| {
                            workspace::close_tab(cx, id);
                        })
                        .child(JbIcon::Close.img().w(px(12.0)).h(px(12.0)))
                })
                .when(!show_close && dirty, |this| {
                    this.child(
                        div()
                            .size(px(6.0))
                            .rounded(px(3.0))
                            .bg(theme.foreground.opacity(0.7)),
                    )
                }),
        )
}
