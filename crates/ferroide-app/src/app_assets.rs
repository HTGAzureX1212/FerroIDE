//! Application asset source: GPUI Kit's bundled assets plus FerroIDE's own.

use std::borrow::Cow;

use ferroide_assets::IDEAssets;
use gpui_kit::{AssetSource, Result, SharedString};

/// Prefix for FerroIDE-owned assets inside the shared asset namespace.
const OWN_PREFIX: &str = "ferroide/";

/// The asset source installed on the application.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(own) = path.strip_prefix(OWN_PREFIX) {
            return Ok(IDEAssets::get(own).map(|file| file.data));
        }

        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        if let Some(own) = path.strip_prefix(OWN_PREFIX) {
            return Ok(IDEAssets::iter()
                .filter(|name| name.starts_with(own))
                .map(SharedString::from)
                .collect());
        }

        gpui_kit::assets::Assets.list(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serves_ferroide_icons() {
        let icon = Assets
            .load("ferroide/icons/folder.svg")
            .expect("asset load");
        let icon = icon.expect("folder icon is bundled");
        assert!(icon.starts_with(b"<"));

        let toml = Assets
            .load("ferroide/icons/file-types/toml.svg")
            .expect("asset load");
        assert!(toml.is_some());
    }

    #[test]
    fn delegates_to_the_gpui_kit_assets() {
        let found = Assets.load("icons/close.svg").expect("asset load");
        assert!(found.is_some());

        let missing = Assets
            .load("ferroide/icons/missing.svg")
            .expect("asset load");
        assert!(missing.is_none());
    }
}
