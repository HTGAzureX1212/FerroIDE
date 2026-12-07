//! Empty project tool window.

use gpui_kit::{
    IntoElement, ParentElement, Styled,
    component::{Theme, v_flex},
    px,
};

/// Render the project tool window.
pub fn render(theme: &Theme) -> impl IntoElement {
    v_flex().size_full().p(px(2.0)).child(
        v_flex()
            .size_full()
            .bg(theme.sidebar)
            .border_1()
            .border_color(theme.border)
            .rounded(px(8.0))
            .overflow_hidden(),
    )
}
