//! Welcome screen shown until a project is opened.

use ferroide_assets::icons::JbIcon;
use gpui_kit::{
    App, Context, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement, Render,
    SharedString, StatefulInteractiveElement, Styled, Window,
    component::{ActiveTheme, Theme, h_flex, v_flex},
    div,
    prelude::FluentBuilder,
    px,
};

use crate::workspace::{self, Workspace};

const SIDEBAR_WIDTH: f32 = 238.0;
const TILE: f32 = 64.0;

/// The small, non-resizable window shown until a project is opened.
pub struct WelcomeWindow;

impl Render for WelcomeWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let workspace = cx.global::<Workspace>();

        v_flex()
            .size_full()
            .bg(theme.tokens.title_bar)
            .child(title_bar(theme))
            .child(render(theme, workspace))
    }
}

/// Compact title bar: the screen's title, then the drag region.
fn title_bar(theme: &Theme) -> impl IntoElement {
    let pad = if cfg!(target_os = "macos") {
        // Leave room for the traffic lights macOS draws for us.
        px(80.0)
    } else {
        px(12.0)
    };

    div()
        .id("welcome-titlebar")
        .h(px(32.0))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .bg(theme.tokens.title_bar)
        .pl(pad)
        .pr(px(8.0))
        .child(
            div()
                .text_size(px(13.0))
                .line_height(px(18.0))
                .font_weight(FontWeight::BOLD)
                .text_color(theme.muted_foreground)
                .child("Welcome to FerroIDE"),
        )
        .child(
            div()
                .flex_1()
                .h_full()
                .on_mouse_down(MouseButton::Left, |event, window, _| {
                    if event.click_count == 2 {
                        window.titlebar_double_click();
                    } else {
                        window.start_window_move();
                    }
                }),
        )
}

/// Render the welcome screen.
pub fn render(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    let background = theme
        .highlight_theme
        .style
        .editor_background
        .unwrap_or(theme.background);

    h_flex()
        .flex_1()
        .w_full()
        .min_h_0()
        .items_stretch()
        .bg(background)
        .child(sidebar(theme))
        .child(main(theme, workspace))
}

fn sidebar(theme: &Theme) -> impl IntoElement {
    v_flex()
        .h_full()
        .w(px(SIDEBAR_WIDTH))
        .flex_shrink_0()
        .p(px(16.0))
        .gap(px(2.0))
        .bg(theme.sidebar)
        .child(
            h_flex()
                .gap(px(8.0))
                .items_center()
                .pb(px(18.0))
                .child(app_logo(26.0, theme))
                .child(
                    v_flex()
                        .gap(px(1.0))
                        .child(
                            div()
                                .text_size(px(14.0))
                                .line_height(px(18.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.foreground)
                                .child("FerroIDE"),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .line_height(px(14.0))
                                .text_color(theme.muted_foreground)
                                .child(ferroide_build_info::VERSION),
                        ),
                ),
        )
        .child(menu_item(theme, "welcome-projects", "Projects", true))
        .child(menu_item(
            theme,
            "welcome-remote",
            "Remote Connections",
            false,
        ))
        .child(menu_item(theme, "welcome-customize", "Customize", false))
        .child(menu_item(theme, "welcome-plugins", "Plugins", false))
        .child(menu_item(theme, "welcome-learn", "Learn", false))
        .child(div().flex_1())
        .child(
            div()
                .id("welcome-settings")
                .size(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.0))
                .hover(|this| this.bg(theme.list_hover))
                .on_click(|_, _, cx| crate::windows::open_settings_window(cx))
                .child(JbIcon::Settings.img().w(px(16.0)).h(px(16.0))),
        )
}

fn menu_item(
    theme: &Theme,
    id: &'static str,
    label: &'static str,
    active: bool,
) -> impl IntoElement {
    div()
        .id(id)
        .h(px(30.0))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .px(px(10.0))
        .rounded(px(4.0))
        .text_size(px(12.5))
        .line_height(px(16.0))
        .when(active, |this| {
            this.bg(theme.list_active).text_color(theme.foreground)
        })
        .when(!active, |this| {
            this.text_color(theme.muted_foreground)
                .hover(|this| this.bg(theme.list_hover))
        })
        .child(label)
}

fn main(theme: &Theme, workspace: &Workspace) -> impl IntoElement {
    v_flex()
        .flex_1()
        .h_full()
        .min_w_0()
        .items_center()
        .justify_center()
        .gap(px(14.0))
        .child(
            div()
                .text_size(px(26.0))
                .line_height(px(32.0))
                .font_weight(FontWeight::BOLD)
                .text_color(theme.foreground)
                .child("Welcome to FerroIDE"),
        )
        .child(
            v_flex()
                .items_center()
                .gap(px(2.0))
                .child(subtitle(
                    theme,
                    "Create a new project to start from scratch.",
                ))
                .child(subtitle(
                    theme,
                    "Open existing project from disk or version control.",
                ))
                .when_some(workspace.project_error.as_ref(), |this, error| {
                    this.child(
                        div()
                            .max_w(px(420.0))
                            .text_center()
                            .pt(px(8.0))
                            .text_size(px(12.0))
                            .line_height(px(16.0))
                            .text_color(theme.danger)
                            .child(error.clone()),
                    )
                }),
        )
        .child(
            h_flex()
                .items_start()
                .gap(px(24.0))
                .pt(px(26.0))
                .child(tile(
                    theme,
                    "welcome-new-project",
                    JbIcon::Project,
                    "New Project",
                    true,
                    None,
                ))
                .child(tile(
                    theme,
                    "welcome-open",
                    JbIcon::Folder,
                    "Open",
                    false,
                    Some(workspace::open_folder),
                ))
                .child(tile(
                    theme,
                    "welcome-clone",
                    JbIcon::Download,
                    "Clone Repository",
                    false,
                    None,
                ))
                .child(tile(
                    theme,
                    "welcome-remote",
                    JbIcon::Ssh,
                    "Connect to Remote",
                    false,
                    None,
                )),
        )
}

fn subtitle(theme: &Theme, text: &'static str) -> impl IntoElement {
    div()
        .text_size(px(13.0))
        .line_height(px(18.0))
        .text_color(theme.muted_foreground)
        .child(text)
}

fn tile(
    theme: &Theme,
    id: &'static str,
    icon: JbIcon,
    label: &'static str,
    primary: bool,
    action: Option<fn(&mut App)>,
) -> impl IntoElement {
    v_flex()
        .id(id)
        .w(px(92.0))
        .items_center()
        .gap(px(8.0))
        .when_some(action, |this, action| {
            this.on_click(move |_, _, cx| action(cx))
        })
        .child(
            div()
                .size(px(TILE))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(8.0))
                .bg(theme.background)
                .border_1()
                .border_color(if primary {
                    theme.primary
                } else {
                    theme.border.opacity(0.0)
                })
                .hover(|this| this.border_color(theme.primary.opacity(0.6)))
                .child(icon.img().w(px(24.0)).h(px(24.0))),
        )
        .child(
            div()
                .text_center()
                .text_size(px(12.5))
                .line_height(px(16.0))
                .text_color(theme.foreground)
                .child(label),
        )
}

fn app_logo(size: f32, theme: &Theme) -> impl IntoElement {
    div()
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .bg(theme.primary)
        .text_size(px(size * 0.38))
        .line_height(px(size))
        .font_weight(FontWeight::BOLD)
        .text_color(theme.primary_foreground)
        .child(SharedString::from("FE"))
}
