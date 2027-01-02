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

    // While the find bar is open it owns the keyboard.
    if cx.global::<Workspace>().find.open && handle_find_key(event, cx) {
        return;
    }

    if modifiers.platform && keystroke.key == "f" {
        workspace::open(cx, false);
        return;
    }
    if modifiers.platform && keystroke.key == "r" {
        workspace::open(cx, true);
        return;
    }

    // Clipboard work happens after the document borrow ends.
    let mut copy_text: Option<String> = None;
    let mut paste = false;
    let mut edited = false;

    let indent = crate::settings::get(cx).indent();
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
                edited = true;
                true
            }
            "delete" => {
                document.delete_forward();
                edited = true;
                true
            }
            "enter" => {
                document.insert_text("\n");
                edited = true;
                true
            }
            "tab" => {
                document.insert_text(&indent);
                edited = true;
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
                    edited = true;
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
                    edited = true;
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
        edited = true;
    }

    if edited {
        cx.global_mut::<Workspace>().editor.pin_active();
        workspace::document_edited(cx);
        workspace::refresh_after_edit(cx);
    }

    if handled {
        let workspace = cx.global::<Workspace>();
        workspace.scroll_to_caret.set(true);
        workspace.caret_visible.set(true);
        cx.refresh_windows();
    }
}

/// Keyboard handling for the find bar. Returns whether the key was consumed.
fn handle_find_key(event: &KeyDownEvent, cx: &mut App) -> bool {
    let keystroke = &event.keystroke;
    let modifiers = keystroke.modifiers;

    match keystroke.key.as_str() {
        "escape" => workspace::close(cx),
        "enter" => {
            if modifiers.shift {
                workspace::previous(cx);
            } else {
                workspace::next(cx);
            }
        }
        "up" => workspace::previous(cx),
        "down" => workspace::next(cx),
        "left" => workspace::move_caret(cx, false),
        "right" => workspace::move_caret(cx, true),
        "home" => workspace::caret_to_edge(cx, false),
        "end" => workspace::caret_to_edge(cx, true),
        "delete" => workspace::delete_forward(cx),
        "tab" => workspace::switch_field(cx),
        "backspace" => workspace::backspace(cx),
        "f" if modifiers.platform => {}
        "r" if modifiers.platform => workspace::toggle_replace(cx),
        "g" if modifiers.platform => workspace::next(cx),
        "v" if modifiers.platform => {
            if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                workspace::type_text(cx, &text);
            }
        }
        "a" if modifiers.platform => {}
        _ if !modifiers.platform && !modifiers.control => {
            let Some(text) = keystroke.key_char.as_deref() else {
                return false;
            };
            workspace::type_text(cx, text);
        }
        _ => return false,
    }

    true
}
