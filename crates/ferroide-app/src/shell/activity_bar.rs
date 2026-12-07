//! Empty vertical activity bars on the left and right window edges.

use gpui_kit::{
    IntoElement, Styled,
    component::{Theme, v_flex},
    px,
};

/// Render the left activity bar.
pub fn render_left(theme: &Theme) -> impl IntoElement {
    v_flex()
        .h_full()
        .w(px(46.0))
        .bg(theme.tokens.title_bar)
        .border_r_1()
        .border_color(theme.border)
}

/// Render the right activity bar.
pub fn render_right(theme: &Theme) -> impl IntoElement {
    v_flex()
        .h_full()
        .w(px(80.0))
        .bg(theme.tokens.title_bar)
        .border_l_1()
        .border_color(theme.border)
}
