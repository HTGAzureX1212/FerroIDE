//! Bottom tool window dock.
//!
//! Follows the IntelliJ tool window language: a compact toolbar with the
//! active tool's title, terminal session controls, and the overflow/hide
//! actions on the right.

use ferroide_ui::components::typography::LabelExt;
use gpui_kit::{
    App, FontWeight, Hsla, IntoElement, ParentElement, Styled,
    assets::IconName,
    component::{
        Icon, Sizable, Theme,
        button::{Button, ButtonVariants},
        h_flex,
        label::Label,
        v_flex,
    },
    div,
    prelude::FluentBuilder,
    px,
};

use crate::workspace::{self, BottomTab, Workspace};

const TOOLBAR_HEIGHT: f32 = 34.0;

/// Render the bottom panel.
pub fn render(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    // Same inset card as the project and editor panes.
    v_flex().size_full().p(px(2.0)).child(
        v_flex()
            .size_full()
            .bg(content_background(theme))
            .rounded(px(8.0))
            .overflow_hidden()
            .child(toolbar(theme, workspace))
            .child(content(theme, workspace)),
    )
}

fn content_background(theme: &Theme) -> Hsla {
    theme
        .highlight_theme
        .style
        .editor_background
        .unwrap_or(theme.background)
}

fn toolbar(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    let active = workspace.bottom_tab;

    h_flex()
        .h(px(TOOLBAR_HEIGHT))
        .w_full()
        .flex_shrink_0()
        .items_center()
        .gap(px(4.0))
        .px(px(8.0))
        .bg(theme.sidebar)
        .child(
            div()
                .flex_shrink_0()
                .pr(px(2.0))
                .text_size(px(12.5))
                .line_height(px(16.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.foreground)
                .child(active.title()),
        )
        .when(active == BottomTab::Terminal, |this| {
            this.child(icon_action(
                "bottom-new-tab",
                IconName::Plus,
                "New Terminal",
                theme,
                None,
            ))
            .child(icon_action(
                "bottom-tab-list",
                IconName::ChevronDown,
                "Terminal Sessions",
                theme,
                None,
            ))
        })
        .child(div().flex_1())
        .child(icon_action(
            "bottom-more",
            IconName::EllipsisVertical,
            "More Actions",
            theme,
            None,
        ))
        .child(icon_action(
            "bottom-hide",
            IconName::Minus,
            "Hide Tool Window",
            theme,
            Some(workspace::toggle_bottom_panel),
        ))
}

fn icon_action(
    id: &'static str,
    icon: IconName,
    tooltip: &'static str,
    theme: &Theme,
    action: Option<fn(&mut App)>,
) -> impl IntoElement {
    let button = Button::new(id)
        .ghost()
        .with_size(px(22.0))
        .icon(
            Icon::new(icon)
                .with_size(px(13.0))
                .text_color(theme.muted_foreground),
        )
        .tooltip(tooltip);

    match action {
        Some(action) => button
            .on_click(move |_, _, cx| action(cx))
            .into_any_element(),
        None => button.into_any_element(),
    }
}

fn content(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    let spacing = theme.spacing_tokens();
    let mono = theme.mono_font_family.clone();

    v_flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .p(spacing.md)
        .child(match workspace.bottom_tab {
            BottomTab::Problems => {
                Label::caption("No problems detected.", theme).into_any_element()
            }
            BottomTab::Terminal => div()
                .whitespace_nowrap()
                .font_family(mono)
                .text_size(px(12.5))
                .line_height(px(18.0))
                .text_color(theme.foreground)
                .child("Terminal will appear here.")
                .into_any_element(),
        })
}
