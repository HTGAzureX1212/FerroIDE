//! Custom title bar for FerroIDE windows.

use gpui_kit::{
    App, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels,
    RenderOnce, SharedString, Styled, TitlebarOptions, Window, WindowOptions,
    component::{ActiveTheme, label::Label},
    div, point,
    prelude::FluentBuilder,
    px,
};

use crate::components::typography::LabelExt;

#[derive(Clone, Copy)]
enum Surface {
    Main,
    Popover,
}

/// The custom title bar rendered at the top of FerroIDE windows.
///
/// The main window uses the plain surface; dialogs use the popover surface.
#[derive(IntoElement)]
pub struct TitleBar {
    title: Option<SharedString>,
    height: Pixels,
    surface: Surface,
    border: bool,
}

impl Default for TitleBar {
    fn default() -> Self {
        Self::new()
    }
}

impl TitleBar {
    /// The main window title bar.
    pub fn new() -> Self {
        Self {
            title: None,
            height: px(44.0),
            surface: Surface::Main,
            border: true,
        }
    }

    /// A dialog title bar with a leading title and the popover surface.
    pub fn dialog(title: impl Into<SharedString>) -> Self {
        Self {
            title: Some(title.into()),
            // Matches the main bar so the title baseline lines up with the
            // macOS traffic lights, which are positioned for a 44px bar.
            height: px(44.0),
            surface: Surface::Popover,
            border: false,
        }
    }

    /// Titlebar options matching this title bar's transparent layout.
    pub const fn title_bar_options() -> TitlebarOptions {
        TitlebarOptions {
            title: None,
            appears_transparent: true,
            // A 16px traffic-light button centered in a 44px bar:
            // 44 = 16 + 2 * 14.
            traffic_light_position: Some(point(px(15.0), px(14.0))),
        }
    }

    /// Window options for a window that renders [`TitleBar`].
    pub fn window_options() -> WindowOptions {
        WindowOptions {
            app_owns_titlebar_drag: true,
            titlebar: Some(Self::title_bar_options()),
            ..Default::default()
        }
    }
}

impl RenderOnce for TitleBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let TitleBar {
            title,
            height,
            surface,
            border,
        } = self;

        let background = match surface {
            Surface::Main => theme.tokens.title_bar,
            Surface::Popover => theme.tokens.popover,
        };
        let text_color = match surface {
            Surface::Main => theme.foreground,
            Surface::Popover => theme.popover_foreground,
        };
        let pad = if cfg!(target_os = "macos") {
            // take into account the traffic lights macOS draws for us
            match surface {
                Surface::Main => px(80.0),
                Surface::Popover => px(96.0),
            }
        } else {
            px(12.0)
        };

        div()
            .id("titlebar")
            .h(height)
            .w_full()
            .flex()
            .items_center()
            .bg(background)
            .text_color(text_color)
            .when(border, |this| {
                this.border_b_1().border_color(theme.title_bar_border)
            })
            .pl(pad)
            .on_mouse_down(MouseButton::Left, |event, window, _| {
                if event.click_count == 2 {
                    window.titlebar_double_click();
                } else {
                    window.start_window_move();
                }
            })
            .children(title.map(|title| {
                Label::body(title, theme)
                    .font_weight(FontWeight::BOLD)
                    .muted(theme)
            }))
    }
}
