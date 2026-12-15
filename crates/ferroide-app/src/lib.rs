//! Application wiring for FerroIDE.
//!
//! Owns startup: GPUI initialization, application directories, bundled fonts,
//! menus, and the main window.

use ferroide_ui::components::window::TitleBar;
use gpui_kit::{
    App, AppContext, KeyBinding, Menu, MenuItem, TitlebarOptions, WindowBounds, WindowKind,
    WindowOptions, application, init, open_window, point, px, size,
};

use crate::{
    about::AboutPopup,
    actions::{
        AboutFerroIDE, CloseTab, OpenFolder, Redo, SaveDocument, ToggleBottomPanel, ToggleSidebar,
        Undo,
    },
    shell::{MainWindow, welcome::WelcomeWindow},
    workspace::Workspace,
};

mod about;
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
    application()
        .with_assets(ferroide_assets::source::Assets)
        .run(|cx| {
            init(cx);

            paths::init(cx);
            fonts::init(cx);
            theme::init(cx);
            workspace::init(cx);

            init_menus(cx);
            open_welcome_window(cx);
        })
}

/// The compact, non-resizable window shown until a project is opened.
fn open_welcome_window(cx: &mut App) {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::centered(None, size(px(980.0), px(680.0)), cx)),
        is_resizable: false,
        titlebar: Some(TitlebarOptions {
            title: None,
            appears_transparent: true,
            // Center the traffic lights in the 32px welcome title bar.
            traffic_light_position: Some(point(px(15.0), px(8.0))),
        }),
        app_owns_titlebar_drag: true,
        ..Default::default()
    };

    let open = open_window(options, cx, |_, cx| cx.new(|_| WelcomeWindow));
    cx.spawn(async move |cx| match open.await {
        Ok((handle, _)) => {
            cx.update(|cx| cx.global_mut::<Workspace>().welcome_window = Some(handle));
        }
        Err(error) => eprintln!("failed to create welcome window: {error}"),
    })
    .detach();
}

/// The full shell window, opened once a project exists.
pub(crate) fn open_main_window(cx: &mut App) {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::centered(
            None,
            size(px(1440.0), px(900.0)),
            cx,
        )),
        window_min_size: Some(size(px(900.0), px(600.0))),
        ..TitleBar::window_options()
    };

    let open = open_window(options, cx, |_, cx| cx.new(|_| MainWindow));
    cx.spawn(async move |cx| match open.await {
        Ok((handle, _)) => {
            cx.update(|cx| cx.global_mut::<Workspace>().main_window = Some(handle));
        }
        Err(error) => eprintln!("failed to create main window: {error}"),
    })
    .detach();
}

fn init_menus(cx: &mut App) {
    cx.set_menus(vec![
        Menu::new("FerroIDE").items(vec![MenuItem::action("About FerroIDE", AboutFerroIDE)]),
        Menu::new("File").items(vec![
            MenuItem::action("Open Folder…", OpenFolder),
            MenuItem::action("Save", SaveDocument),
            MenuItem::action("Close Tab", CloseTab),
        ]),
        Menu::new("Edit").items(vec![
            MenuItem::action("Undo", Undo),
            MenuItem::action("Redo", Redo),
        ]),
        Menu::new("View").items(vec![
            MenuItem::action("Toggle Sidebar", ToggleSidebar),
            MenuItem::action("Toggle Bottom Panel", ToggleBottomPanel),
        ]),
    ]);

    cx.bind_keys([
        KeyBinding::new("cmd-o", OpenFolder, None),
        KeyBinding::new("cmd-s", SaveDocument, None),
        KeyBinding::new("cmd-w", CloseTab, None),
        KeyBinding::new("cmd-z", Undo, None),
        KeyBinding::new("cmd-shift-z", Redo, None),
        KeyBinding::new("cmd-b", ToggleSidebar, None),
        KeyBinding::new("cmd-j", ToggleBottomPanel, None),
    ]);

    cx.on_action(|_: &AboutFerroIDE, cx| {
        show_about_popup(cx);
    });
    cx.on_action(|_: &OpenFolder, cx| workspace::open_folder(cx));
    cx.on_action(|_: &SaveDocument, cx| workspace::save_active_document(cx));
    cx.on_action(|_: &CloseTab, cx| workspace::close_active_tab(cx));
    cx.on_action(|_: &Undo, cx| workspace::undo(cx));
    cx.on_action(|_: &Redo, cx| workspace::redo(cx));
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

    let open = open_window(options, cx, |_, cx| cx.new(|_| AboutPopup));
    cx.spawn(async move |_| {
        if let Err(error) = open.await {
            eprintln!("failed to show about popup: {error}");
        }
    })
    .detach();
}
