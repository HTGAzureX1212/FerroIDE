//! Embedded assets for FerroIDE.
//!
//! Everything under `assets/` is embedded at compile time with rust-embed:
//!
//! - `assets/fonts/` — UI and editor fonts, exposed through [`bundled_fonts`]
//! - `assets/themes/` — bundled theme sets, read with [`IDEAssets::get`]
//! - `assets/icons/` — optional SVG overrides for path-based GPUI assets
//!
//! Fonts are registered by the application's font bootstrap; theme JSON is
//! handed to the theme registry by the application.

pub mod file_type;
pub mod icons;
pub mod source;

use std::borrow::Cow;

use gpui_kit::{AssetSource, SharedString};
use rust_embed::RustEmbed;

/// Assets embedded from the crate's `assets/` directory.
///
/// Font bytes are exposed through [`bundled_fonts`], and theme JSON can be read
/// with [`IDEAssets::get`].
#[derive(RustEmbed)]
#[folder = "assets/"]
pub struct IDEAssets;

impl AssetSource for IDEAssets {
    fn load(&self, _: &str) -> gpui_kit::Result<Option<Cow<'static, [u8]>>> {
        todo!()
    }

    fn list(&self, _: &str) -> gpui_kit::Result<Vec<SharedString>> {
        todo!()
    }
}

/// Every font file under `assets/fonts`, ready for the text system.
///
/// Only `.ttf` and `.otf` files are returned. Paths are sorted so registration
/// order is deterministic regardless of the filesystem.
pub fn bundled_fonts() -> Vec<Cow<'static, [u8]>> {
    let mut paths: Vec<_> = IDEAssets::iter()
        .filter(|path| path.starts_with("fonts/"))
        .filter(|path| path.ends_with(".ttf") || path.ends_with(".otf"))
        .collect();
    paths.sort();

    paths
        .iter()
        .filter_map(|path| IDEAssets::get(path.as_ref()))
        .map(|file| file.data)
        .collect()
}

#[cfg(test)]
mod tests;
