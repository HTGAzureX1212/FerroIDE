//! Bottom panel placeholders.

use ferroide_ui::components::typography::LabelExt;
use gpui_kit::{
    IntoElement, ParentElement, Styled,
    component::{
        Theme,
        label::Label,
        tab::{Tab, TabBar},
        v_flex,
    },
    div, px,
};

use crate::workspace::{self, BottomTab, Workspace};

/// Render the bottom panel.
pub fn render(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    let spacing = theme.spacing_tokens();

    v_flex()
        .size_full()
        .bg(theme.tokens.background)
        .child(
            div()
                .h(px(34.0))
                .w_full()
                .bg(theme.tokens.tab_bar)
                .border_b_1()
                .border_color(theme.border)
                .child(
                    TabBar::new("bottom-tabs")
                        .children([
                            Tab::new().label("Problems"),
                            Tab::new().label("Terminal"),
                            Tab::new().label("Output"),
                        ])
                        .selected_index(workspace.bottom_tab.index())
                        .on_click(|index, _, cx| {
                            workspace::select_bottom_tab(cx, BottomTab::from_index(*index));
                        }),
                ),
        )
        .child(
            v_flex()
                .flex_1()
                .p(spacing.md)
                .child(match workspace.bottom_tab {
                    BottomTab::Problems => {
                        Label::caption("No problems detected.", theme).into_any_element()
                    }
                    BottomTab::Terminal => {
                        Label::caption("Terminal will appear here.", theme).into_any_element()
                    }
                    BottomTab::Output => Label::caption("No output.", theme).into_any_element(),
                }),
        )
}
