//! Opening files, tabs, and mouse-driven editing.

use ferroide_editor::{Document, DocumentId, Offset, Selection};
use ferroide_vfs::VfsPath;
use gpui_kit::{App, AppContext};

use crate::workspace::{self as ws, PendingClose, Workspace, lsp};

/// Select a tree entry, then open it in the editor.
pub fn open_project_file(cx: &mut App, path: &VfsPath) {
    open_path(cx, path, false);
}

/// Open a file in the transient preview tab, replacing the previous preview.
pub fn preview_project_file(cx: &mut App, path: &VfsPath) {
    open_path(cx, path, true);
}

fn open_path(cx: &mut App, path: &VfsPath, preview: bool) {
    if let Some(project) = cx.global_mut::<Workspace>().project.as_mut() {
        project.select(path);
    }

    let (vfs, already_open, pending) = {
        let workspace = cx.global_mut::<Workspace>();
        let already_open = workspace.editor.activate_path(path);
        let pending = !already_open && workspace.editor.mark_pending(path);
        (workspace.vfs.clone(), already_open, pending)
    };

    cx.refresh_windows();
    if already_open || !pending {
        return;
    }

    let path = path.clone();
    cx.spawn(async move |cx| {
        let load = cx.background_spawn({
            let vfs = vfs.clone();
            let path = path.clone();
            async move { Document::load(vfs.as_ref(), path) }
        });
        let result = load.await;

        cx.update(|cx| {
            let (opened_text, jump) = {
                let workspace = cx.global_mut::<Workspace>();
                workspace.editor.clear_pending(&path);
                let mut jump = None;
                let opened_text = match result {
                    Ok(document) => {
                        let text = document.text().to_string();
                        if preview {
                            workspace.editor.open_preview(document);
                        } else {
                            workspace.editor.open(document);
                        }
                        workspace.editor_error = None;

                        // Reveal a diagnostic clicked before the file loaded.
                        if let Some((target, position)) = workspace.pending_jump.clone()
                            && target == path
                        {
                            workspace.pending_jump = None;
                            jump = Some(position);
                        }
                        Some(text)
                    }
                    Err(error) => {
                        workspace.editor_error = Some(error.to_string());
                        None
                    }
                };
                (opened_text, jump)
            };

            if let Some(text) = &opened_text {
                lsp::did_open(cx, &path, text);
            }
            if let Some(position) = jump {
                lsp::jump_to(cx, position);
            }

            cx.refresh_windows();
            crate::session::save_workspace(cx);
        });
    })
    .detach();
}

pub fn undo(cx: &mut App) {
    if cx
        .global_mut::<Workspace>()
        .editor
        .active_document_mut()
        .is_some_and(|document| document.undo())
    {
        lsp::document_edited(cx);
        cx.refresh_windows();
    }
}

pub fn redo(cx: &mut App) {
    if cx
        .global_mut::<Workspace>()
        .editor
        .active_document_mut()
        .is_some_and(|document| document.redo())
    {
        lsp::document_edited(cx);
        cx.refresh_windows();
    }
}

pub fn activate_tab(cx: &mut App, id: DocumentId) {
    let workspace = cx.global_mut::<Workspace>();
    workspace.mouse_anchor = None;
    if workspace.editor.activate(id) {
        workspace
            .editor_scroll
            .set_offset(gpui_kit::Point::default());
        scroll_active_tab_into_view(workspace);
        cx.refresh_windows();
    }
}

/// Ask the tab strip to reveal the active tab on its next prepaint.
fn scroll_active_tab_into_view(workspace: &Workspace) {
    if let Some(index) = workspace.editor.active_index() {
        workspace.tab_scroll.scroll_to_item(index);
    }
}

/// Close the active tab, asking first when it has unsaved changes.
pub fn close_active_tab(cx: &mut App) {
    let Some(id) = cx.global::<Workspace>().editor.active_id() else {
        return;
    };
    close_tab(cx, id);
}

/// Close one tab, asking first when it has unsaved changes.
pub fn close_tab(cx: &mut App, id: DocumentId) {
    let dirty = cx
        .global::<Workspace>()
        .editor
        .document(id)
        .is_some_and(Document::is_dirty);

    if dirty {
        cx.global_mut::<Workspace>().pending_close = Some(PendingClose::Tab(id));
        cx.refresh_windows();
    } else {
        close_document(cx, id);
    }
    ws::find::refresh_after_edit(cx);
    crate::session::save_workspace(cx);
}

/// Close a tab and tell its language server.
pub fn close_document(cx: &mut App, id: DocumentId) {
    let path = cx
        .global::<Workspace>()
        .editor
        .document(id)
        .and_then(|document| document.path().cloned());

    cx.global_mut::<Workspace>().editor.close(id);
    if let Some(path) = path {
        lsp::did_close(cx, &path);
    }
    cx.refresh_windows();
}

/// Select text with the mouse. `anchor` is kept while dragging.
pub fn mouse_down(cx: &mut App, offset: Offset, click_count: usize, shift: bool) {
    let workspace = cx.global_mut::<Workspace>();
    let Some(document) = workspace.editor.active_document_mut() else {
        return;
    };

    workspace.caret_visible.set(true);

    if click_count >= 2 {
        document.select_word_at(offset);
        workspace.mouse_anchor = None;
    } else if shift {
        let anchor = document.selection().anchor;
        document.set_selection(Selection::new(anchor, offset));
        workspace.mouse_anchor = Some(anchor);
    } else {
        document.set_selection(Selection::caret(offset));
        workspace.mouse_anchor = Some(offset);
    }
    cx.refresh_windows();
}

/// Extend the selection while the left button is held.
pub fn mouse_drag(cx: &mut App, offset: Offset) {
    let workspace = cx.global_mut::<Workspace>();
    let Some(anchor) = workspace.mouse_anchor else {
        return;
    };
    if let Some(document) = workspace.editor.active_document_mut() {
        document.set_selection(Selection::new(anchor, offset));
        cx.refresh_windows();
    }
}

pub fn mouse_up(cx: &mut App) {
    if cx.global_mut::<Workspace>().mouse_anchor.take().is_some() {
        cx.refresh_windows();
    }
}
