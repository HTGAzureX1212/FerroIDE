//! The "About FerroIDE" window.

use std::env::consts::{ARCH, OS};

use ferroide_ui::components::{typography::LabelExt, window::TitleBar};
use gpui_kit::{
    ClipboardItem, Context, FontWeight, IntoElement, ParentElement, Render, Styled, Window,
    component::{
        ActiveTheme, Theme,
        button::{Button, ButtonVariants},
        h_flex,
        label::Label,
        v_flex,
    },
    div, px,
};

const VERSION: &str = ferroide_build_info::VERSION;
const BUILD_NUMBER: &str = ferroide_build_info::BUILD_NUMBER;
const AUTHOR: &str = env!("CARGO_PKG_AUTHORS");
const LICENSE: &str = env!("CARGO_PKG_LICENSE");
const RUST_VERSION: &str = env!("CARGO_PKG_RUST_VERSION");

const LOGO_SIZE: f32 = 100.0;
const LOGO_RADIUS: f32 = 12.0;

const BUTTON_HEIGHT: f32 = 30.0;
const BUTTON_PADDING_X: f32 = 16.0;
const BUTTON_TEXT_SIZE: f32 = 14.0;

/// Content for the About window.
pub struct AboutPopup;

impl Render for AboutPopup {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let spacing = theme.spacing_tokens();

        v_flex()
            .size_full()
            .bg(theme.tokens.popover)
            .text_color(theme.popover_foreground)
            .child(TitleBar::dialog("About FerroIDE"))
            .child(
                v_flex()
                    .flex_1()
                    .w_full()
                    .p(spacing.xl)
                    .gap(spacing.lg)
                    .child(header(theme))
                    .child(div().flex_1())
                    .child(footer(theme)),
            )
    }
}

fn header(theme: &Theme) -> impl IntoElement {
    let spacing = theme.spacing_tokens();

    h_flex()
        .items_start()
        .gap(spacing.lg)
        .child(logo(theme))
        .child(
            v_flex()
                .flex_1()
                .gap(spacing.xs)
                .child(Label::heading(format!("FerroIDE {VERSION}"), theme))
                .child(Label::detail(
                    format!("Build #{BUILD_NUMBER} · Rust {RUST_VERSION}"),
                    theme,
                ))
                .child(details(theme)),
        )
}

fn logo(theme: &Theme) -> impl IntoElement {
    div()
        .flex_shrink_0()
        .size(px(LOGO_SIZE))
        .rounded(px(LOGO_RADIUS))
        .flex()
        .items_center()
        .justify_center()
        .bg(theme.primary)
        .text_size(px(24.0))
        .font_weight(FontWeight::BOLD)
        .text_color(theme.primary_foreground)
        .child("FE")
}

fn details(theme: &Theme) -> impl IntoElement {
    v_flex()
        .child(section(
            theme,
            [Label::detail(format!("License: {LICENSE}"), theme)],
        ))
        .child(section(
            theme,
            [
                Label::detail(format!("Runtime: Rust {RUST_VERSION}"), theme),
                Label::detail(format!("Target: {ARCH}-{OS}"), theme),
            ],
        ))
        .child(section(
            theme,
            [
                Label::detail("Powered by open-source software", theme),
                Label::detail(format!("Copyright © 2026 {AUTHOR}"), theme),
            ],
        ))
}

fn section(
    theme: &Theme,
    children: impl IntoIterator<Item = impl IntoElement>,
) -> impl IntoElement {
    let spacing = theme.spacing_tokens();

    v_flex().mt(spacing.md).gap(spacing.xs).children(children)
}

fn footer(theme: &Theme) -> impl IntoElement {
    let spacing = theme.spacing_tokens();

    h_flex()
        .justify_end()
        .gap(spacing.md)
        .child(
            Button::new("about-close")
                .h(px(BUTTON_HEIGHT))
                .px(px(BUTTON_PADDING_X))
                .accessibility_label("Close")
                .child(div().text_size(px(BUTTON_TEXT_SIZE)).child("Close"))
                .on_click(|_, window, _| window.remove_window()),
        )
        .child(
            Button::new("about-copy-close")
                .primary()
                .h(px(BUTTON_HEIGHT))
                .px(px(BUTTON_PADDING_X))
                .accessibility_label("Copy and Close")
                .child(
                    div()
                        .text_size(px(BUTTON_TEXT_SIZE))
                        .child("Copy and Close"),
                )
                .on_click(|_, window, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(about_text()));
                    window.remove_window();
                }),
        )
}

fn about_text() -> String {
    format!(
        "FerroIDE {VERSION}\n\
         Build #{BUILD_NUMBER} · Rust {RUST_VERSION}\n\
         \n\
         License: {LICENSE}\n\
         \n\
         Runtime: Rust {RUST_VERSION}\n\
         Target: {ARCH}-{OS}\n\
         \n\
         Powered by open-source software\n\
         Copyright © 2026 {AUTHOR}"
    )
}
