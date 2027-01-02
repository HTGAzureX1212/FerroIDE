//! Saving documents and the unsaved-changes confirmation flow.

use std::time::SystemTime;

use ferroide_editor::DocumentId;
use gpui_kit::{AnyWindowHandle, App, AppContext, Window};

use crate::workspace::{PendingClose, Workspace, lsp};

/// Write the active document through the VFS on the background executor.
pub fn save_active_document(cx: &mut App) {
    let Some(id) = cx.global::<Workspace>().editor.active_id() else {
        return;
    };
    spawn_save(cx, id, AfterSave::Nothing);
}

/// Cancel a pending close request.
pub fn confirm_cancel(cx: &mut App) {
    cx.global_mut::<Workspace>().pending_close = None;
    cx.refresh_windows();
}

/// Discard changes and complete the pending close.
pub fn confirm_discard(cx: &mut App, window: &mut Window) {
    match cx.global_mut::<Workspace>().pending_close.take() {
        Some(PendingClose::Tab(id)) => {
            crate::workspace::editor::close_document(cx, id);
            crate::session::save_workspace(cx);
        }
        Some(PendingClose::Window) => {
            cx.global_mut::<Workspace>().editor.close_all();
            window.remove_window();
        }
        None => {}
    }
}

/// Save the pending close's documents, then close.
pub fn confirm_save(cx: &mut App, window: &mut Window) {
    match cx.global_mut::<Workspace>().pending_close.take() {
        Some(PendingClose::Tab(id)) => spawn_save(cx, id, AfterSave::CloseTab),
        Some(PendingClose::Window) => {
            let handle = window.window_handle();
            let dirty = cx.global::<Workspace>().editor.dirty_documents();
            spawn_save_chain(cx, dirty, handle);
        }
        None => {}
    }
}

/// What to do once a save finishes.
enum AfterSave {
    Nothing,
    CloseTab,
    /// Save the rest of the chain, then close the window.
    Chain(Vec<DocumentId>, AnyWindowHandle),
}

fn spawn_save_chain(cx: &mut App, ids: Vec<DocumentId>, handle: AnyWindowHandle) {
    match ids.split_first() {
        Some((first, rest)) => spawn_save(cx, *first, AfterSave::Chain(rest.to_vec(), handle)),
        None => {
            cx.update_window(handle, |_, window, _| window.remove_window())
                .ok();
        }
    }
}

fn spawn_save(cx: &mut App, id: DocumentId, after: AfterSave) {
    let Some((path, history_id, bytes, vfs)) = (|| {
        let workspace = cx.global::<Workspace>();
        let document = workspace.editor.document(id)?;
        if !document.is_dirty() {
            return None;
        }
        Some((
            document.path()?.clone(),
            document.history_id(),
            document.serialized_text().into_bytes(),
            workspace.vfs.clone(),
        ))
    })() else {
        // Nothing to write: still honor the follow-up.
        finish_save(cx, id, after, Ok(None));
        return;
    };

    cx.spawn(async move |cx| {
        let write = cx.background_spawn({
            let vfs = vfs.clone();
            let path = path.clone();
            async move {
                vfs.write(&path, &bytes)?;
                vfs.metadata(&path)
            }
        });
        let result = write.await;

        cx.update(|cx| {
            let outcome = match result {
                Ok(metadata) => Ok(Some((history_id, metadata.len, metadata.modified))),
                Err(error) => Err(error.to_string()),
            };
            finish_save(cx, id, after, outcome);
        });
    })
    .detach();
}

fn finish_save(
    cx: &mut App,
    id: DocumentId,
    after: AfterSave,
    outcome: Result<Option<(u64, u64, Option<SystemTime>)>, String>,
) {
    match outcome {
        Ok(saved) => {
            let saved_text = {
                let workspace = cx.global_mut::<Workspace>();
                if let Some((history_id, len, modified)) = saved
                    && let Some(document) = workspace.editor.document_mut(id)
                {
                    document.mark_saved(history_id, len, modified);
                }
                workspace.editor_error = None;

                workspace.editor.document(id).and_then(|document| {
                    let path = document.path()?.clone();
                    Some((path, document.text().to_string()))
                })
            };
            if let Some((path, text)) = saved_text {
                lsp::did_save(cx, &path, &text);
            }
        }
        Err(error) => {
            let workspace = cx.global_mut::<Workspace>();
            workspace.editor_error = Some(error);
            workspace.pending_close = None;
            cx.refresh_windows();
            return;
        }
    }

    let workspace = cx.global_mut::<Workspace>();
    let cleaned = workspace
        .editor
        .document(id)
        .is_none_or(|document| !document.is_dirty());

    match after {
        AfterSave::Nothing => {}
        AfterSave::CloseTab => {
            if cleaned {
                workspace.editor.close(id);
            }
        }
        AfterSave::Chain(rest, handle) => {
            cx.refresh_windows();
            spawn_save_chain(cx, rest, handle);
            return;
        }
    }
    cx.refresh_windows();
}
