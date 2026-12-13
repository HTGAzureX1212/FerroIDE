//! Close confirmation overlay.

use gpui_kit::{
    IntoElement, ParentElement, Styled,
    component::{
        Theme,
        button::{Button, ButtonVariants},
        h_flex, v_flex,
    },
    div, px,
};

use crate::workspace::{self, PendingClose, Workspace};

/// Render the unsaved-changes dialog over the editor.
pub fn confirm_overlay(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    let (title, detail) = match workspace.pending_close {
        Some(PendingClose::Tab(id)) => {
            let name = workspace
                .editor
                .document(id)
                .map(|document| document.title().to_string())
                .unwrap_or_default();
            ("Save changes?", format!("{name} has unsaved changes."))
        }
        Some(PendingClose::Window) => (
            "Save changes?",
            "Some files have unsaved changes.".to_string(),
        ),
        None => ("Save changes?", String::new()),
    };

    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(gpui_kit::black().opacity(0.35))
        .child(
            v_flex()
                .w(px(380.0))
                .gap(px(14.0))
                .p(px(18.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(theme.border)
                .bg(theme.popover)
                .text_color(theme.popover_foreground)
                .shadow_lg()
                .child(
                    div()
                        .text_size(px(14.0))
                        .line_height(px(19.0))
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .line_height(px(17.0))
                        .text_color(theme.muted_foreground)
                        .child(detail),
                )
                .child(
                    h_flex()
                        .justify_end()
                        .gap(px(8.0))
                        .child(
                            Button::new("close-discard")
                                .danger()
                                .on_click(|_, window, cx| workspace::confirm_discard(cx, window))
                                .child("Discard"),
                        )
                        .child(
                            Button::new("close-cancel")
                                .on_click(|_, _, cx| workspace::confirm_cancel(cx))
                                .child("Cancel"),
                        )
                        .child(
                            Button::new("close-save")
                                .primary()
                                .on_click(|_, window, cx| workspace::confirm_save(cx, window))
                                .child("Save"),
                        ),
                ),
        )
}
