//! Application settings, persisted to `AppPaths::settings_file()`.
//!
//! Settings are edited in the settings window and applied live: theme,
//! editor metrics, and behavior flags are all read from the `Settings`
//! global.

use gpui_kit::{App, Global};
use serde::{Deserialize, Serialize};

use crate::paths;

/// Section shown in the settings window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SettingsSection {
    #[default]
    Appearance,
    Editor,
    Behavior,
    Plugins,
}

impl SettingsSection {
    pub const fn title(self) -> &'static str {
        match self {
            Self::Appearance => "Appearance",
            Self::Editor => "Editor",
            Self::Behavior => "Behavior",
            Self::Plugins => "Plugins",
        }
    }
}

/// Visual and behavioral preferences.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Name of an active theme from the theme registry.
    pub theme: String,
    /// Editor font size in pixels.
    pub font_size: f32,
    /// Editor line height in pixels.
    pub line_height: f32,
    /// Spaces inserted by Tab.
    pub tab_size: usize,
    /// Reopen the last project and tabs on launch.
    pub restore_session: bool,
    /// Ask before closing with unsaved changes.
    pub confirm_on_close: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: crate::theme::DEFAULT_THEME.to_string(),
            font_size: 13.0,
            line_height: 20.0,
            tab_size: 4,
            restore_session: true,
            confirm_on_close: true,
        }
    }
}

impl Settings {
    /// Read `settings.json`. Missing or invalid files mean defaults.
    pub fn load(cx: &App) -> Self {
        let file = paths::get(cx).settings_file();
        let Ok(contents) = std::fs::read_to_string(file) else {
            return Self::default();
        };

        serde_json::from_str(&contents).unwrap_or_default()
    }

    /// Write `settings.json`.
    pub fn save(&self, cx: &App) {
        let file = paths::get(cx).settings_file();
        if let Some(parent) = file.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(file, json);
        }
    }

    /// Tab insertion text.
    pub fn indent(&self) -> String {
        " ".repeat(self.tab_size.clamp(1, 16))
    }
}

struct SettingsGlobal(Settings);

impl Global for SettingsGlobal {}

/// Register settings at startup and apply them.
pub fn init(cx: &mut App) {
    let settings = Settings::load(cx);
    cx.set_global(SettingsGlobal(settings));
    apply(cx);
}

/// The current settings.
pub fn get(cx: &App) -> &Settings {
    &cx.global::<SettingsGlobal>().0
}

/// Mutate settings, save them, and reapply everything.
pub fn update(cx: &mut App, edit: impl FnOnce(&mut Settings)) {
    edit(&mut cx.global_mut::<SettingsGlobal>().0);
    let settings = cx.global::<SettingsGlobal>().0.clone();
    settings.save(cx);
    apply(cx);
    cx.refresh_windows();
}

/// Push the current settings into the theme and the workspace.
pub fn apply(cx: &mut App) {
    let settings = cx.global::<SettingsGlobal>().0.clone();

    crate::theme::apply(cx, &settings.theme);
    crate::workspace::apply_editor_settings(cx, &settings);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_shipped_editor() {
        let settings = Settings::default();

        assert_eq!(settings.theme, "Islands Dark");
        assert_eq!(settings.font_size, 13.0);
        assert_eq!(settings.line_height, 20.0);
        assert_eq!(settings.indent(), "    ");
        assert!(settings.restore_session);
        assert!(settings.confirm_on_close);
    }

    #[test]
    fn tab_size_is_clamped() {
        let settings = Settings {
            tab_size: 0,
            ..Default::default()
        };
        assert_eq!(settings.indent(), " ");

        let settings = Settings {
            tab_size: 99,
            ..Default::default()
        };
        assert_eq!(settings.indent().len(), 16);
    }

    #[test]
    fn partial_json_falls_back_to_defaults() {
        let settings: Settings = serde_json::from_str(r#"{"font_size": 15.0}"#).expect("parse");

        assert_eq!(settings.font_size, 15.0);
        assert_eq!(settings.theme, "Islands Dark");
        assert_eq!(settings.tab_size, 4);
    }
}
