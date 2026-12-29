//! A square, hoverable icon button.

use ferroide_assets::icons::JbIcon;
use gpui_kit::{
    App, AppContext, ElementId, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled,
    component::{Theme, tooltip::Tooltip},
    div,
    prelude::FluentBuilder,
    px,
};

/// A square, hoverable icon button.
///
/// The icon is drawn at 60% of `size`. With no action the button is dimmed and
/// inert; with no tooltip nothing is attached.
pub fn icon_button(
    id: impl Into<ElementId>,
    icon: JbIcon,
    size: f32,
    theme: &Theme,
    tooltip: Option<&'static str>,
    action: Option<fn(&mut App)>,
) -> impl IntoElement {
    div()
        .id(id)
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .when(action.is_some(), |this| {
            this.hover(|this| this.bg(theme.list_hover))
        })
        .when(action.is_none(), |this| this.opacity(0.45))
        .when_some(tooltip, |this, tooltip| {
            this.tooltip(move |_, cx| cx.new(|_| Tooltip::new(tooltip)).into())
        })
        .when_some(action, |this, action| {
            this.on_click(move |_, _, cx| action(cx))
        })
        .child(icon.img().w(px(size * 0.6)).h(px(size * 0.6)))
}
