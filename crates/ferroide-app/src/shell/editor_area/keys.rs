//! Keyboard editing for the active document.

use ferroide_editor::Motion;
use gpui_kit::{App, ClipboardItem, KeyDownEvent, Window};

use crate::workspace::{self, Workspace};

pub fn handle_key(event: &KeyDownEvent, _: &mut Window, cx: &mut App) {
    let keystroke = &event.keystroke;
    let modifiers = keystroke.modifiers;
    let extend = modifiers.shift;

    if keystroke.key == "escape" && cx.global::<Workspace>().pending_close.is_some() {
        workspace::confirm_cancel(cx);
        return;
    }

    // Clipboard work happens after the document borrow ends.
    let mut copy_text: Option<String> = None;
    let mut paste = false;

    let handled = {
        let workspace = cx.global_mut::<Workspace>();
        let Some(document) = workspace.editor.active_document_mut() else {
            return;
        };

        match keystroke.key.as_str() {
            "left" => {
                let motion = if modifiers.platform {
                    Motion::LineStart
                } else if modifiers.alt {
                    Motion::WordLeft
                } else {
                    Motion::Left
                };
                document.move_cursor(motion, extend);
                true
            }
            "right" => {
                let motion = if modifiers.platform {
                    Motion::LineEnd
                } else if modifiers.alt {
                    Motion::WordRight
                } else {
                    Motion::Right
                };
                document.move_cursor(motion, extend);
                true
            }
            "up" => {
                let motion = if modifiers.platform {
                    Motion::DocumentStart
                } else {
                    Motion::Up
                };
                document.move_cursor(motion, extend);
                true
            }
            "down" => {
                let motion = if modifiers.platform {
                    Motion::DocumentEnd
                } else {
                    Motion::Down
                };
                document.move_cursor(motion, extend);
                true
            }
            "home" => {
                document.move_cursor(Motion::LineStart, extend);
                true
            }
            "end" => {
                document.move_cursor(Motion::LineEnd, extend);
                true
            }
            "backspace" => {
                document.backspace();
                true
            }
            "delete" => {
                document.delete_forward();
                true
            }
            "enter" => {
                document.insert_text("\n");
                true
            }
            "tab" => {
                document.insert_text("    ");
                true
            }
            "escape" => {
                document.collapse_selection();
                true
            }
            "a" if modifiers.platform => {
                document.select_all();
                true
            }
            "c" if modifiers.platform => {
                copy_text = Some(document.selected_text().to_string());
                true
            }
            "x" if modifiers.platform => {
                let text = document.selected_text().to_string();
                if !text.is_empty() {
                    copy_text = Some(text);
                    document.insert_text("");
                }
                true
            }
            "v" if modifiers.platform => {
                paste = true;
                true
            }
            _ => {
                if modifiers.platform || modifiers.control {
                    false
                } else if let Some(text) = keystroke.key_char.as_deref() {
                    document.insert_text(text);
                    true
                } else {
                    false
                }
            }
        }
    };

    if let Some(text) = copy_text
        && !text.is_empty()
    {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
    }

    if paste
        && let Some(text) = cx.read_from_clipboard().and_then(|item| item.text())
        && let Some(document) = cx.global_mut::<Workspace>().editor.active_document_mut()
    {
        document.insert_text(&text);
    }

    if handled {
        let workspace = cx.global::<Workspace>();
        workspace.scroll_to_caret.set(true);
        workspace.caret_visible.set(true);
        cx.refresh_windows();
    }
}
