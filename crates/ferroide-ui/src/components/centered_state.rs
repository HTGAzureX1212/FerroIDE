//! A centered empty/loading/error state for a panel.

use ferroide_assets::icons::JbIcon;
use gpui_kit::{
    FontWeight, IntoElement, ParentElement, Styled,
    component::{Theme, v_flex},
    div, px,
};

/// A centered empty/loading/error state for a panel.
pub fn centered_state(
    icon: JbIcon,
    title: &str,
    detail: Option<&str>,
    theme: &Theme,
) -> impl IntoElement {
    v_flex()
        .size_full()
        .items_center()
        .justify_center()
        .gap(px(7.0))
        .p(px(18.0))
        .child(icon.img().w(px(26.0)).h(px(26.0)))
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
