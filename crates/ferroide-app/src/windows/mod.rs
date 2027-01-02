//! Application windows and how they are opened.
//!
//! - [`welcome`]: the small, non-resizable window shown until a project opens
//! - [`settings`]: the settings window
//! - [`about`]: the About window
//!
//! The main shell window is opened by [`open_main_window`]. Menu commands and
//! key bindings live in [`crate::menus`].

pub mod about;
pub mod settings;
pub mod welcome;

pub use about::AboutPopup;
use ferroide_ui::components::window::TitleBar;
use gpui_kit::{
    App, AppContext, TitlebarOptions, WindowBounds, WindowKind, WindowOptions, open_window, point,
    px, size,
};
pub use settings::SettingsWindow;
pub use welcome::WelcomeWindow;

use crate::workspace::Workspace;

/// The compact, non-resizable window shown until a project is opened.
pub fn open_welcome_window(cx: &mut App) {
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
pub fn open_main_window(cx: &mut App) {
    let window_bounds = cx
        .global::<Workspace>()
        .session
        .window
        .and_then(|window| {
            // Ignore unusable geometry (a disconnected display, a corrupt
            // file) instead of opening an invisible window.
            let usable = window.width >= 400.0
                && window.height >= 300.0
                && window.x.is_finite()
                && window.y.is_finite();
            usable.then(|| {
                WindowBounds::Windowed(gpui_kit::Bounds {
                    origin: point(px(window.x), px(window.y)),
                    size: size(px(window.width), px(window.height)),
                })
            })
        })
        .unwrap_or_else(|| WindowBounds::centered(None, size(px(1440.0), px(900.0)), cx));
    let options = WindowOptions {
        window_bounds: Some(window_bounds),
        window_min_size: Some(size(px(900.0), px(600.0))),
        ..TitleBar::window_options()
    };

    let open = open_window(options, cx, |_, cx| cx.new(|_| crate::shell::MainWindow));
    cx.spawn(async move |cx| match open.await {
        Ok((handle, _)) => {
            cx.update(|cx| cx.global_mut::<Workspace>().main_window = Some(handle));
        }
        Err(error) => eprintln!("failed to create main window: {error}"),
    })
    .detach();
}

/// Open the settings window, or focus it when already open.
pub fn open_settings_window(cx: &mut App) {
    if let Some(handle) = cx.global::<Workspace>().settings_window {
        cx.update_window(handle, |_, window, _| window.activate_window())
            .ok();
        return;
    }

    let options = WindowOptions {
        window_bounds: Some(WindowBounds::centered(None, size(px(760.0), px(540.0)), cx)),
        kind: WindowKind::PopUp,
        is_minimizable: false,
        ..TitleBar::window_options()
    };

    let open = open_window(options, cx, |_, cx| cx.new(|_| SettingsWindow));
    cx.spawn(async move |cx| match open.await {
        Ok((handle, _)) => {
            cx.update(|cx| {
                cx.global_mut::<Workspace>().settings_window = Some(handle);
            });
        }
        Err(error) => eprintln!("failed to show settings window: {error}"),
    })
    .detach();
}

/// Show the About window.
pub fn show_about_popup(cx: &mut App) {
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
