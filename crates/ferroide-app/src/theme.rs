//! Installation of the bundled default theme.
//!
//! The theme catalog is read from the embedded assets crate, registered with
//! [`ThemeRegistry`], and the Islands Dark theme is made active.

use gpui_kit::{
    App, WindowAppearance,
    component::{Theme, ThemeRegistry},
};

const THEME_FILE: &str = "themes/islands-dark.json";
const DEFAULT_THEME: &str = "Islands Dark";

/// Register the bundled theme set and activate Islands Dark.
///
/// Call this after the application and bundled fonts are initialized, and
/// before opening any windows.
pub fn init(cx: &mut App) {
    let file = ferroide_assets::IDEAssets::get(THEME_FILE).expect("bundled theme file is missing");
    let json = std::str::from_utf8(&file.data).expect("bundled theme must be UTF-8");

    ThemeRegistry::global_mut(cx)
        .load_themes_from_str(json)
        .expect("bundled theme set is valid");

    let config = ThemeRegistry::global(cx)
        .themes()
        .get(DEFAULT_THEME)
        .cloned()
        .expect("bundled default theme is registered");

    Theme::update(cx, |theme| theme.apply_config(&config));

    // Islands Dark is a dark-only theme; keep native window chrome in step.
    cx.set_window_appearance(Some(WindowAppearance::Dark));
}
