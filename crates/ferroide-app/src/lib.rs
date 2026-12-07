//! Application wiring for FerroIDE.
//!
//! Owns startup: GPUI initialization, application directories, bundled fonts,
//! menus, and the main window.

use ferroide_ui::{components::window::TitleBar, popup::about::AboutPopup};
use gpui_kit::{
    App, AppContext, Menu, MenuItem, WindowBounds, WindowKind, WindowOptions, application, assets,
    init, open_window, px, size,
};

use crate::{
    actions::{AboutFerroIDE, ToggleBottomPanel, ToggleSidebar},
    shell::MainWindow,
};

mod actions;
mod fonts;
pub mod paths;
mod shell;
mod theme;
mod workspace;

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
        workspace::init(cx);

        init_menus(cx);

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(
                None,
                size(px(1440.0), px(900.0)),
                cx,
            )),
            window_min_size: Some(size(px(900.0), px(600.0))),
            ..TitleBar::window_options()
        };

        open_window(options, cx, |_, cx| cx.new(|_| MainWindow)).expect("failed to create window");
    })
}

fn init_menus(cx: &mut App) {
    cx.set_menus(vec![
        Menu::new("FerroIDE").items(vec![MenuItem::action("About FerroIDE", AboutFerroIDE)]),
        Menu::new("View").items(vec![
            MenuItem::action("Toggle Sidebar", ToggleSidebar),
            MenuItem::action("Toggle Bottom Panel", ToggleBottomPanel),
        ]),
    ]);

    cx.on_action(|_: &AboutFerroIDE, cx| {
        show_about_popup(cx);
    });
    cx.on_action(|_: &ToggleSidebar, cx| workspace::toggle_sidebar(cx));
    cx.on_action(|_: &ToggleBottomPanel, cx| {
        workspace::toggle_bottom_panel(cx);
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
