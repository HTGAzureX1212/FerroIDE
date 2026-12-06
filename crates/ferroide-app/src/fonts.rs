//! Font registration for FerroIDE.
//!
//! Every font embedded under `ferroide-assets/assets/fonts` is registered with
//! the text system before any window or theme is created.

use gpui_kit::App;

/// Register every font embedded under `ferroide-assets/assets/fonts`.
///
/// Does nothing when no fonts are bundled. Call this before applying a theme
/// that names one of the bundled families.
pub fn init(cx: &mut App) {
    let fonts = ferroide_assets::bundled_fonts();
    if fonts.is_empty() {
        return;
    }

    cx.text_system()
        .add_fonts(fonts)
        .expect("failed to register bundled fonts");
}
