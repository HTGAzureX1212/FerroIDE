//! Asset, theme, and icon tests.

use gpui_kit::component::{ThemeMode, ThemeSet};

use super::IDEAssets;

#[test]
fn every_bundled_icon_parses() {
    let options = resvg::usvg::Options::default();
    let mut checked = 0;

    for path in
        IDEAssets::iter().filter(|path| path.starts_with("icons/") && path.ends_with(".svg"))
    {
        let file = IDEAssets::get(&path).expect("embedded icon");
        resvg::usvg::Tree::from_data(&file.data, &options)
            .unwrap_or_else(|error| panic!("{path}: {error}"));
        checked += 1;
    }

    assert!(checked > 0, "no icons were checked");
}

#[test]
fn render_icon_contact_sheet() {
    use resvg::tiny_skia::{Color, Paint, Pixmap, Rect, Transform};

    let options = resvg::usvg::Options::default();
    let icons: Vec<_> = IDEAssets::iter()
        .filter(|path| path.starts_with("icons/") && path.ends_with(".svg"))
        .map(|path| {
            let file = IDEAssets::get(&path).expect("embedded icon");
            (path, file)
        })
        .collect();

    const CELL: u32 = 40;
    const COLS: u32 = 12;
    let rows = (icons.len() as u32).div_ceil(COLS);
    let mut pixmap = Pixmap::new(COLS * CELL, rows.max(1) * CELL).expect("pixmap");
    pixmap.fill(Color::from_rgba8(0x19, 0x1A, 0x1C, 255));

    let mut tile = Paint::default();
    tile.set_color_rgba8(0x2B, 0x2D, 0x30, 255);

    for (index, (_, file)) in icons.iter().enumerate() {
        let x = (index as u32 % COLS) * CELL;
        let y = (index as u32 / COLS) * CELL;
        pixmap.fill_rect(
            Rect::from_xywh(x as f32, y as f32, CELL as f32, CELL as f32).expect("rect"),
            &tile,
            Transform::default(),
            None,
        );

        let tree = resvg::usvg::Tree::from_data(&file.data, &options).expect("svg tree");
        let transform =
            Transform::from_translate(x as f32 + 4.0, y as f32 + 4.0).pre_scale(2.0, 2.0);
        resvg::render(&tree, transform, &mut pixmap.as_mut());
    }

    let out = std::env::temp_dir().join("ferroide-icon-sheet.png");
    pixmap.save_png(&out).expect("write sheet");
    println!("icon sheet: {}", out.display());
    assert!(icons.len() >= 72);
}

#[test]
fn highlight_editor_background_deserializes() {
    let file = IDEAssets::get("themes/islands-dark.json").expect("theme is embedded");
    let value: serde_json::Value = serde_json::from_slice(&file.data).expect("valid json");
    let highlight = value["themes"][0]["highlight"].clone();
    let style: gpui_kit::component::highlighter::HighlightThemeStyle =
        serde_json::from_value(highlight).expect("valid style");

    assert_eq!(
        style.editor_background,
        Some(gpui_kit::rgb(0x191A1C).into())
    );
}

#[test]
fn applied_theme_uses_the_editor_background() {
    let file = IDEAssets::get("themes/islands-dark.json").expect("theme is embedded");
    let set: ThemeSet = serde_json::from_slice(&file.data).expect("valid theme set");
    let config = std::rc::Rc::new(set.themes[0].clone());

    let mut theme = gpui_kit::component::Theme::default();
    theme.apply_config(&config);

    assert_eq!(
        theme.highlight_theme.style.editor_background,
        Some(gpui_kit::rgb(0x191A1C).into())
    );
}

#[test]
fn bundled_theme_parses() {
    let file = IDEAssets::get("themes/islands-dark.json").expect("theme is embedded");
    let set: ThemeSet = serde_json::from_slice(&file.data).expect("valid theme set");

    assert_eq!(set.themes.len(), 1);

    let theme = &set.themes[0];
    assert_eq!(theme.name.as_ref(), "Islands Dark");
    assert_eq!(theme.mode, ThemeMode::Dark);
    assert_eq!(theme.font_family.as_deref(), Some("Inter 18pt"));
    assert_eq!(theme.mono_font_family.as_deref(), Some("Iosevka"));
    assert_eq!(theme.colors.background.as_deref(), Some("#26282C"));
    assert_eq!(theme.colors.foreground.as_deref(), Some("#DFE1E5"));
    assert_eq!(theme.colors.popover.as_deref(), Some("#1E1F22"));
    assert_eq!(theme.colors.button_primary.as_deref(), Some("#3871E1"));

    let highlight = theme.highlight.as_ref().expect("highlight section");
    assert_eq!(
        highlight.editor_background,
        Some(gpui_kit::rgb(0x191A1C).into())
    );
    assert!(highlight.syntax.keyword.is_some());
    assert!(highlight.syntax.comment_doc.is_some());
}
