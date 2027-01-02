//! Native menu bar, key bindings, and action handlers.

use gpui_kit::{App, KeyBinding, Menu, MenuItem};

use crate::{
    actions::{
        AboutFerroIDE, CloseTab, OpenFolder, OpenSettings, Redo, SaveDocument, ToggleBottomPanel,
        ToggleSidebar, Undo,
    },
    windows, workspace,
};

/// Install the menu bar, key bindings, and action handlers.
pub fn init(cx: &mut App) {
    cx.set_menus(vec![
        Menu::new("FerroIDE").items(vec![
            MenuItem::action("Settings…", OpenSettings),
            MenuItem::action("About FerroIDE", AboutFerroIDE),
        ]),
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
        KeyBinding::new("cmd-,", OpenSettings, None),
    ]);

    cx.on_action(|_: &AboutFerroIDE, cx| windows::show_about_popup(cx));
    cx.on_action(|_: &OpenSettings, cx| windows::open_settings_window(cx));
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
