//! Find/replace bar at the top of the editor.
//!
//! Follows the IntelliJ search bar: one compact row with the query field,
//! inline option toggles (`Cc`, `W`, `.*`), the result count, navigation, and
//! the close action. The replace row appears below when toggled.

use ferroide_assets::icons::JbIcon;
use gpui_kit::{
    App, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    component::{Theme, h_flex, v_flex},
    div,
    prelude::FluentBuilder,
    px,
};

use crate::workspace::{self, FindField, FindState, Workspace};

/// Render the find bar.
pub fn render(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    v_flex()
        .flex_shrink_0()
        // Inset from the editor's edges and rounded like the other islands.
        .mx(px(6.0))
        .mt(px(6.0))
        .mb(px(3.0))
        .gap(px(3.0))
        .px(px(6.0))
        .py(px(4.0))
        .rounded(px(6.0))
        .bg(theme.tokens.tab_bar)
        .child(query_row(theme, workspace))
        .when(workspace.find.replace_visible, |this| {
            this.child(replace_row(theme, workspace))
        })
}

fn query_row(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    let find = &workspace.find;

    h_flex()
        .w_full()
        .gap(px(4.0))
        .items_center()
        .child(replace_chevron(theme, find.replace_visible))
        .child(
            field(theme, "find-query", find.focus == FindField::Query)
                .on_click(|_, _, cx| workspace::focus_field(cx, FindField::Query))
                .child(JbIcon::Search.img().w(px(14.0)).h(px(14.0)))
                .child(field_text(
                    theme,
                    &find.query,
                    find.query_caret,
                    find.focus == FindField::Query,
                    "Search",
                ))
                .child(option_icon(
                    "find-replace-toggle",
                    JbIcon::Replace,
                    find.replace_visible,
                    theme,
                    workspace::toggle_replace,
                ))
                .child(option_text(
                    "find-case",
                    "Cc",
                    find.case_sensitive,
                    theme,
                    workspace::toggle_case_sensitive,
                ))
                .child(option_text(
                    "find-word",
                    "W",
                    find.whole_words,
                    theme,
                    workspace::toggle_whole_words,
                ))
                .child(option_text(
                    "find-regex",
                    ".*",
                    find.regex,
                    theme,
                    workspace::toggle_regex,
                )),
        )
        .child(result_count(theme, find))
        .child(ferroide_ui::components::icon_button::icon_button(
            "find-previous",
            JbIcon::ChevronUp,
            22.0,
            theme,
            None,
            Some(workspace::previous),
        ))
        .child(ferroide_ui::components::icon_button::icon_button(
            "find-next",
            JbIcon::ChevronDown,
            22.0,
            theme,
            None,
            Some(workspace::next),
        ))
        .child(ferroide_ui::components::icon_button::icon_button(
            "find-filter",
            JbIcon::Filter,
            22.0,
            theme,
            None,
            None,
        ))
        .child(ferroide_ui::components::icon_button::icon_button(
            "find-more",
            JbIcon::More,
            22.0,
            theme,
            None,
            None,
        ))
        .child(ferroide_ui::components::icon_button::icon_button(
            "find-close",
            JbIcon::Close,
            22.0,
            theme,
            None,
            Some(workspace::close),
        ))
}

fn replace_row(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    let find = &workspace.find;

    h_flex()
        .w_full()
        .gap(px(4.0))
        .items_center()
        .child(div().w(px(18.0)).flex_shrink_0())
        .child(
            field(theme, "find-replace", find.focus == FindField::Replace)
                .on_click(|_, _, cx| workspace::focus_field(cx, FindField::Replace))
                .child(field_text(
                    theme,
                    &find.replacement,
                    find.replace_caret,
                    find.focus == FindField::Replace,
                    "Replace",
                )),
        )
        .child(text_action(
            "replace-one",
            "Replace",
            !find.matches.is_empty(),
            theme,
            workspace::replace_current,
        ))
        .child(text_action(
            "replace-all",
            "Replace All",
            !find.matches.is_empty(),
            theme,
            workspace::replace_all,
        ))
}

fn replace_chevron(theme: &Theme, expanded: bool) -> impl IntoElement {
    div()
        .id("find-toggle-replace")
        .w(px(18.0))
        .h(px(24.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(3.0))
        .hover(|this| this.bg(theme.list_hover))
        .on_click(|_, _, cx| workspace::toggle_replace(cx))
        .child(
            (if expanded {
                JbIcon::ChevronDown
            } else {
                JbIcon::ChevronRight
            })
            .img()
            .w(px(12.0))
            .h(px(12.0)),
        )
}

fn field(theme: &Theme, id: &'static str, focused: bool) -> gpui_kit::Stateful<gpui_kit::Div> {
    h_flex()
        .id(id)
        .flex_1()
        .min_w_0()
        .h(px(24.0))
        .px(px(6.0))
        .gap(px(4.0))
        .items_center()
        .rounded(px(4.0))
        .bg(theme.background)
        .border_1()
        .border_color(if focused {
            theme.primary
        } else {
            theme.border.opacity(0.7)
        })
        .text_size(px(12.0))
        .line_height(px(16.0))
}

fn field_text(
    theme: &Theme,
    value: &str,
    caret: usize,
    focused: bool,
    placeholder: &'static str,
) -> impl IntoElement {
    let caret = caret.min(value.len());
    let (before, after) = value.split_at(caret);

    h_flex()
        .flex_1()
        .min_w_0()
        .gap(px(1.0))
        .items_center()
        .whitespace_nowrap()
        .when(value.is_empty(), |this| {
            this.child(
                div()
                    .text_color(theme.muted_foreground.opacity(0.8))
                    .child(placeholder),
            )
        })
        .when(!value.is_empty(), |this| {
            this.child(div().text_color(theme.foreground).child(before.to_string()))
        })
        .when(focused, |this| {
            this.child(
                div()
                    .flex_shrink_0()
                    .w(px(1.0))
                    .h(px(13.0))
                    .bg(theme.foreground),
            )
        })
        .when(!after.is_empty(), |this| {
            this.child(div().text_color(theme.foreground).child(after.to_string()))
        })
}

fn result_count(theme: &Theme, find: &FindState) -> impl IntoElement {
    let label = if find.match_count() == 0 {
        "0 results".to_string()
    } else {
        format!(
            "{} of {}",
            find.current_number().unwrap_or(1),
            find.match_count()
        )
    };

    div()
        .flex_shrink_0()
        .min_w(px(56.0))
        .px(px(4.0))
        .text_size(px(11.0))
        .line_height(px(14.0))
        .text_color(theme.muted_foreground)
        .child(label)
}

fn option_text(
    id: &'static str,
    label: &'static str,
    active: bool,
    theme: &Theme,
    action: fn(&mut App),
) -> impl IntoElement {
    div()
        .id(id)
        .h(px(18.0))
        .px(px(4.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .rounded(px(3.0))
        .text_size(px(11.0))
        .line_height(px(14.0))
        .when(active, |this| {
            this.bg(theme.list_active).text_color(theme.foreground)
        })
        .when(!active, |this| {
            this.text_color(theme.muted_foreground)
                .hover(|this| this.bg(theme.list_hover))
        })
        .on_click(move |_, _, cx| action(cx))
        .child(label)
}

fn option_icon(
    id: &'static str,
    icon: JbIcon,
    active: bool,
    theme: &Theme,
    action: fn(&mut App),
) -> impl IntoElement {
    div()
        .id(id)
        .size(px(18.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(3.0))
        .when(active, |this| this.bg(theme.list_active))
        .when(!active, |this| this.hover(|this| this.bg(theme.list_hover)))
        .on_click(move |_, _, cx| action(cx))
        .child(icon.img().w(px(12.0)).h(px(12.0)))
}

fn text_action(
    id: &'static str,
    label: &'static str,
    enabled: bool,
    theme: &Theme,
    action: fn(&mut App),
) -> impl IntoElement {
    div()
        .id(id)
        .h(px(22.0))
        .px(px(8.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .rounded(px(4.0))
        .text_size(px(11.5))
        .line_height(px(15.0))
        .text_color(if enabled {
            theme.foreground
        } else {
            theme.muted_foreground
        })
        .border_1()
        .border_color(theme.border)
        .when(enabled, |this| {
            this.hover(|this| this.bg(theme.list_hover))
                .on_click(move |_, _, cx| action(cx))
        })
        .when(!enabled, |this| this.opacity(0.5))
        .child(label)
}
