//! Application wiring for FerroIDE.
//!
//! Owns startup: GPUI initialization, application directories, bundled fonts,
//! menus, and the main window.

use ferroide_ui::{components::window::TitleBar, popup::about::AboutPopup};
use gpui_kit::{
    App, AppContext, Context, IntoElement, Menu, MenuItem, ParentElement, Render, Styled, Window,
    WindowBounds, WindowKind, WindowOptions, application, assets, component::ActiveTheme, div,
    init, open_window, px, size,
};

use crate::actions::AboutFerroIDE;

mod actions;
mod fonts;
pub mod paths;
mod theme;

/// Start FerroIDE.
///
/// Initializes GPUI and the application-owned state, registers the bundled
/// fonts and theme, then opens the main window.
pub fn run() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);

        paths::init(cx);
        fonts::init(cx);
        theme::init(cx);

        init_menus(cx);

        let options = WindowOptions {
            window_min_size: None,
            ..TitleBar::window_options()
        };

        open_window(options, cx, |_, cx| cx.new(|_| MainWindow)).expect("failed to create window");
    })
}

/// The main FerroIDE window shell.
struct MainWindow;

impl Render for MainWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(cx.theme().tokens.background)
            .child(TitleBar::new())
    }
}

fn init_menus(cx: &mut App) {
    cx.set_menus(vec![
        Menu::new("FerroIDE").items(vec![MenuItem::action("About FerroIDE", AboutFerroIDE)]),
    ]);

    cx.on_action(|_: &AboutFerroIDE, cx| {
        show_about_popup(cx);
    });
}

fn show_about_popup(cx: &mut App) {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::centered(None, size(px(474.0), px(412.0)), cx)),
        kind: WindowKind::PopUp,
        is_resizable: false,
        is_minimizable: false,
        ..TitleBar::window_options()
    };

    open_window(options, cx, |_, cx| cx.new(|_| AboutPopup)).expect("failed to show about popup");
}
