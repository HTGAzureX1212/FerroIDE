//! The settings window.
//!
//! A modal-style window with a section list on the left and the active
//! section's controls on the right. Every change is applied immediately and
//! persisted through [`crate::settings::update`].

use ferroide_ui::components::{icon_button, window::TitleBar};
use gpui_kit::{
    App, Context, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window,
    component::{ActiveTheme, Theme, ThemeRegistry, h_flex, v_flex},
    div,
    prelude::FluentBuilder,
    px,
};

use crate::{
    settings::{self, SettingsSection},
    workspace::Workspace,
};

/// Content of the settings window.
pub struct SettingsWindow;

impl Render for SettingsWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let section = cx.global::<Workspace>().settings_section;
        let settings = settings::get(cx).clone();

        v_flex()
            .size_full()
            .bg(theme.popover)
            .text_color(theme.popover_foreground)
            .child(TitleBar::dialog("Settings"))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .child(nav(theme, section))
                    .child(section_content(cx, theme, section, &settings)),
            )
    }
}

const SECTIONS: [(SettingsSection, &str); 4] = [
    (SettingsSection::Appearance, "Appearance"),
    (SettingsSection::Editor, "Editor"),
    (SettingsSection::Behavior, "Behavior"),
    (SettingsSection::Plugins, "Plugins"),
];

fn nav(theme: &Theme, active: SettingsSection) -> impl IntoElement {
    v_flex()
        .w(px(180.0))
        .flex_shrink_0()
        .gap(px(1.0))
        .p(px(10.0))
        .children(SECTIONS.iter().map(|(section, label)| {
            let section = *section;
            let selected = section == active;

            div()
                .id(ElementId::named_usize(
                    "settings-nav",
                    section_index(section),
                ))
                .h(px(30.0))
                .w_full()
                .flex()
                .items_center()
                .px(px(8.0))
                .rounded(px(4.0))
                .text_size(px(12.5))
                .line_height(px(16.0))
                .when(selected, |this| {
                    this.bg(theme.list_active).text_color(theme.foreground)
                })
                .when(!selected, |this| {
                    this.text_color(theme.popover_foreground)
                        .hover(|this| this.bg(theme.list_hover))
                })
                .on_click(move |_, _, cx| crate::workspace::show_settings_section(cx, section))
                .child(*label)
        }))
}

fn section_index(section: SettingsSection) -> usize {
    SECTIONS
        .iter()
        .position(|(candidate, _)| *candidate == section)
        .unwrap_or(0)
}

fn section_content(
    cx: &App,
    theme: &Theme,
    section: SettingsSection,
    settings: &settings::Settings,
) -> impl IntoElement {
    v_flex()
        .flex_1()
        .min_w_0()
        .gap(px(2.0))
        .p(px(18.0))
        .child(
            div()
                .pb(px(10.0))
                .text_size(px(15.0))
                .line_height(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .child(section.title()),
        )
        .when(section == SettingsSection::Appearance, |this| {
            this.child(group_label(theme, "Theme")).children(
                ThemeRegistry::global(cx)
                    .sorted_themes()
                    .into_iter()
                    .map(|config| {
                        let name = config.name.to_string();
                        let selected = settings.theme == name;

                        h_flex()
                            .id(format!("settings-theme-{name}"))
                            .h(px(28.0))
                            .w_full()
                            .px(px(8.0))
                            .gap(px(8.0))
                            .items_center()
                            .rounded(px(4.0))
                            .text_size(px(12.5))
                            .line_height(px(16.0))
                            .when(selected, |this| this.bg(theme.list_active))
                            .when(!selected, |this| {
                                this.hover(|this| this.bg(theme.list_hover))
                            })
                            .on_click(move |_, _, cx| {
                                let name = name.clone();
                                settings::update(cx, |settings| settings.theme = name);
                            })
                            .child(
                                div()
                                    .size(px(12.0))
                                    .rounded(px(6.0))
                                    .border_1()
                                    .border_color(theme.muted_foreground)
                                    .when(selected, |this| {
                                        this.border_color(theme.primary).bg(theme.primary)
                                    }),
                            )
                            .child(config.name.clone().to_string())
                    }),
            )
        })
        .when(section == SettingsSection::Editor, |this| {
            this.child(group_label(theme, "Font"))
                .child(stepper(
                    theme,
                    "settings-font-size",
                    "Font size",
                    format!("{:.0} pt", settings.font_size),
                    |cx| adjust_font_size(cx, -1.0),
                    |cx| adjust_font_size(cx, 1.0),
                ))
                .child(stepper(
                    theme,
                    "settings-line-height",
                    "Line height",
                    format!("{:.0} px", settings.line_height),
                    |cx| adjust_line_height(cx, -1.0),
                    |cx| adjust_line_height(cx, 1.0),
                ))
                .child(group_label(theme, "Indentation"))
                .child(stepper(
                    theme,
                    "settings-tab-size",
                    "Tab size",
                    format!("{} spaces", settings.tab_size),
                    |cx| {
                        settings::update(cx, |settings| {
                            settings.tab_size = settings.tab_size.saturating_sub(1).max(1);
                        })
                    },
                    |cx| {
                        settings::update(cx, |settings| {
                            settings.tab_size = (settings.tab_size + 1).min(16);
                        })
                    },
                ))
        })
        .when(section == SettingsSection::Behavior, |this| {
            this.child(group_label(theme, "Startup"))
                .child(toggle(
                    theme,
                    "settings-restore-session",
                    "Reopen the last project on startup",
                    "Restores the project, open tabs, and layout.",
                    settings.restore_session,
                    |cx| settings::update(cx, |settings| settings.restore_session ^= true),
                ))
                .child(group_label(theme, "Closing"))
                .child(toggle(
                    theme,
                    "settings-confirm-close",
                    "Confirm before closing with unsaved changes",
                    "Asks to save, discard, or cancel.",
                    settings.confirm_on_close,
                    |cx| settings::update(cx, |settings| settings.confirm_on_close ^= true),
                ))
        })
        .when(section == SettingsSection::Plugins, |this| {
            this.child(
                div()
                    .text_size(px(12.5))
                    .line_height(px(17.0))
                    .text_color(theme.muted_foreground)
                    .child("Plugins will be managed here."),
            )
        })
}

fn adjust_font_size(cx: &mut App, delta: f32) {
    settings::update(cx, |settings| {
        settings.font_size = (settings.font_size + delta).clamp(8.0, 32.0);
    });
}

fn adjust_line_height(cx: &mut App, delta: f32) {
    settings::update(cx, |settings| {
        settings.line_height = (settings.line_height + delta).clamp(10.0, 64.0);
    });
}

fn group_label(theme: &Theme, text: &'static str) -> impl IntoElement {
    div()
        .pt(px(10.0))
        .pb(px(4.0))
        .text_size(px(11.0))
        .line_height(px(14.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.muted_foreground)
        .child(text)
}

fn stepper(
    theme: &Theme,
    id: &'static str,
    label: &'static str,
    value: String,
    decrement: fn(&mut App),
    increment: fn(&mut App),
) -> impl IntoElement {
    h_flex()
        .h(px(32.0))
        .w_full()
        .max_w(px(460.0))
        .items_center()
        .child(
            div()
                .flex_1()
                .text_size(px(12.5))
                .line_height(px(16.0))
                .child(label),
        )
        .child(
            h_flex()
                .gap(px(4.0))
                .items_center()
                .child(icon_button(
                    ElementId::named_usize(id, 0),
                    ferroide_assets::icons::JbIcon::ChevronDown,
                    22.0,
                    theme,
                    None,
                    Some(decrement),
                ))
                .child(
                    div()
                        .min_w(px(78.0))
                        .text_center()
                        .text_size(px(12.0))
                        .line_height(px(16.0))
                        .text_color(theme.foreground)
                        .child(value),
                )
                .child(icon_button(
                    ElementId::named_usize(id, 1),
                    ferroide_assets::icons::JbIcon::ChevronUp,
                    22.0,
                    theme,
                    None,
                    Some(increment),
                )),
        )
}

fn toggle(
    theme: &Theme,
    id: &'static str,
    label: &'static str,
    description: &'static str,
    checked: bool,
    action: fn(&mut App),
) -> impl IntoElement {
    h_flex()
        .id(id)
        .w_full()
        .max_w(px(520.0))
        .gap(px(8.0))
        .py(px(6.0))
        .items_start()
        .rounded(px(4.0))
        .hover(|this| this.bg(theme.list_hover))
        .on_click(move |_, _, cx| action(cx))
        .child(
            div()
                .mt(px(2.0))
                .size(px(14.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(3.0))
                .border_1()
                .border_color(if checked {
                    theme.primary
                } else {
                    theme.muted_foreground
                })
                .when(checked, |this| {
                    this.child(div().size(px(6.0)).rounded(px(1.0)).bg(theme.primary))
                }),
        )
        .child(
            v_flex()
                .gap(px(1.0))
                .child(div().text_size(px(12.5)).line_height(px(16.0)).child(label))
                .child(
                    div()
                        .text_size(px(11.0))
                        .line_height(px(14.0))
                        .text_color(theme.muted_foreground)
                        .child(description),
                ),
        )
}
