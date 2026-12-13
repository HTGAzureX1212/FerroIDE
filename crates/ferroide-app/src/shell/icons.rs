//! JetBrains platform icons bundled with FerroIDE.
//!
//! The SVGs live in `ferroide-assets/assets/icons/jetbrains` and are served by
//! the application asset source under `ferroide/icons/jetbrains/...`.
//! This enum is a curated subset; add a variant and the matching SVG to grow it.

use gpui_kit::{SharedString, assets::IconNamed, component::Icon};

/// A bundled JetBrains icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum JbIcon {
    // Tree and file types
    Folder,
    Rust,
    Toml,
    Json,
    Markdown,
    Yaml,
    Text,
    Xml,
    Package,
    Locked,
    // Controls and chrome
    ChevronRight,
    ChevronDown,
    Close,
    CollapseAll,
    Settings,
    Error,
    Project,
    Hide,
}

impl JbIcon {
    /// Path relative to the FerroIDE asset root.
    pub const fn file(self) -> &'static str {
        match self {
            Self::Folder => "icons/jetbrains/folder.svg",
            Self::Rust => "icons/jetbrains/rust.svg",
            Self::Toml => "icons/jetbrains/toml.svg",
            Self::Json => "icons/jetbrains/json.svg",
            Self::Markdown => "icons/jetbrains/markdown.svg",
            Self::Yaml => "icons/jetbrains/yaml.svg",
            Self::Text => "icons/jetbrains/text.svg",
            Self::Xml => "icons/jetbrains/xml.svg",
            Self::Package => "icons/jetbrains/package.svg",
            Self::Locked => "icons/jetbrains/locked.svg",
            Self::ChevronRight => "icons/jetbrains/chevron-right.svg",
            Self::ChevronDown => "icons/jetbrains/chevron-down.svg",
            Self::Close => "icons/jetbrains/close.svg",
            Self::CollapseAll => "icons/jetbrains/collapse-all.svg",
            Self::Settings => "icons/jetbrains/settings.svg",
            Self::Error => "icons/jetbrains/error.svg",
            Self::Project => "icons/jetbrains/project.svg",
            Self::Hide => "icons/jetbrains/hide.svg",
        }
    }

    /// Full asset path understood by the application asset source.
    pub fn path(self) -> SharedString {
        format!("ferroide/{}", self.file()).into()
    }

    /// Render this icon; size and color come from the usual element styles.
    pub fn icon(self) -> Icon {
        Icon::new(self)
    }
}

impl IconNamed for JbIcon {
    fn path(self) -> SharedString {
        self.path()
    }
}
