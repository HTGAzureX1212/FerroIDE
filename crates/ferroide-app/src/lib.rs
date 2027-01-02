//! Application wiring for FerroIDE.
//!
//! Owns startup: GPUI initialization, application state (paths, fonts, theme,
//! settings, workspace), menus, and the initial window.

use gpui_kit::{application, init};

pub mod paths;

mod actions;
mod fonts;
mod menus;
mod session;
mod settings;
mod shell;
mod theme;
mod windows;
mod workspace;

/// Start FerroIDE.
///
/// Initializes GPUI and the application-owned state, registers the bundled
/// fonts and theme, then reopens the last session or shows the welcome window.
pub fn run() {
    application()
        .with_assets(ferroide_assets::source::Assets)
        .run(|cx| {
            init(cx);

            paths::init(cx);
            fonts::init(cx);
            theme::init(cx);
            workspace::init(cx);
            settings::init(cx);

            menus::init(cx);
            // Keep the subscription: dropping it would unsubscribe.
            std::mem::forget(cx.on_window_closed(|cx, window_id| {
                let workspace = cx.global_mut::<crate::workspace::Workspace>();
                if workspace
                    .settings_window
                    .is_some_and(|handle| handle.window_id() == window_id)
                {
                    workspace.settings_window = None;
                }
            }));

            if !(settings::get(cx).restore_session && session::restore(cx)) {
                windows::open_welcome_window(cx);
            }
        })
}
