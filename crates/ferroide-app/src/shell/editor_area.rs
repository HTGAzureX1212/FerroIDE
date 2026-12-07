//! Editor area with an empty-project welcome state.

use ferroide_ui::components::typography::LabelExt;
use gpui_kit::{
    IntoElement, ParentElement, Styled,
    component::{Theme, label::Label, v_flex},
    div, px,
};

/// Render the editor area.
pub fn render(theme: &Theme) -> impl IntoElement {
    let spacing = theme.spacing_tokens();
    let editor_background = theme
        .highlight_theme
        .style
        .editor_background
        .unwrap_or(theme.background);

    v_flex().size_full().p(px(2.0)).child(
        v_flex()
            .size_full()
            .bg(editor_background)
            .border_1()
            .border_color(theme.border)
            .rounded(px(8.0))
            .overflow_hidden()
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        v_flex()
                            .items_center()
                            .gap(spacing.sm)
                            .child(Label::heading("Welcome to FerroIDE", theme))
                            .child(Label::detail("Open a folder to get started.", theme)),
                    ),
            ),
    )
}
