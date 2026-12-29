//! Application-level actions.

use gpui_kit::actions;

actions!(
    ferroide_app,
    [
        AboutFerroIDE,
        CloseTab,
        OpenFolder,
        OpenSettings,
        Redo,
        SaveDocument,
        ToggleSidebar,
        ToggleBottomPanel,
        Undo
    ]
);
