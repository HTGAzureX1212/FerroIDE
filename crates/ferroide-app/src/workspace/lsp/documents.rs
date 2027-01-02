//! Document synchronization with language servers, and jumping to
//! diagnostics.

use ferroide_lsp::Diagnostic;
use ferroide_vfs::VfsPath;
use gpui_kit::App;

use crate::workspace::{self, LspSession, Workspace};

/// Send `didOpen` for every open document once a server is ready.
pub(super) fn open_documents(cx: &mut App) {
    let documents: Vec<(VfsPath, String)> = {
        let workspace = cx.global::<Workspace>();
        workspace
            .editor
            .tabs()
            .iter()
            .filter_map(|tab| workspace.editor.document(tab.id()))
            .filter_map(|document| {
                let path = document.path()?.clone();
                Some((path, document.text().to_string()))
            })
            .collect()
    };

    for (path, text) in documents {
        did_open(cx, &path, &text);
    }

    // Flush opens that arrived before initialization finished.
    let workspace = cx.global_mut::<Workspace>();
    for session in &mut workspace.lsp {
        if !session.initialized {
            continue;
        }
        for (path, text) in session.pending_opens.drain(..) {
            let version = session.versions.entry(path.clone()).or_insert(0);
            *version += 1;
            if session.opened.insert(path.clone()) {
                let _ = session
                    .client
                    .did_open(path.as_path(), &session.language_id, &text);
            }
        }
    }
}

pub(super) fn session_for<'a>(
    workspace: &'a mut Workspace,
    path: &VfsPath,
) -> Option<&'a mut LspSession> {
    let language = workspace.languages.language_for_path(path.as_path());
    workspace
        .lsp
        .iter_mut()
        .find(|session| session.language == language && session.initialized)
}

/// Tell the server a document opened.
pub fn did_open(cx: &mut App, path: &VfsPath, text: &str) {
    let workspace = cx.global_mut::<Workspace>();
    let language = workspace.languages.language_for_path(path.as_path());
    let Some(session) = workspace
        .lsp
        .iter_mut()
        .find(|session| session.language == language)
    else {
        return;
    };

    if !session.initialized {
        session.pending_opens.retain(|(pending, _)| pending != path);
        session.pending_opens.push((path.clone(), text.to_string()));
        return;
    }

    let version = session.versions.entry(path.clone()).or_insert(0);
    *version += 1;
    if session.opened.insert(path.clone()) {
        let _ = session
            .client
            .did_open(path.as_path(), &session.language_id, text);
    }
}

/// Send the document's full text after an edit.
pub fn did_change(cx: &mut App, path: &VfsPath, text: &str) {
    let workspace = cx.global_mut::<Workspace>();
    if let Some(session) = session_for(workspace, path)
        && session.opened.contains(path)
    {
        let version = session.versions.entry(path.clone()).or_insert(0);
        *version += 1;
        let _ = session.client.did_change(path.as_path(), *version, text);
    }
}

/// Tell the server a document was saved.
pub fn did_save(cx: &mut App, path: &VfsPath, text: &str) {
    let workspace = cx.global_mut::<Workspace>();
    if let Some(session) = session_for(workspace, path)
        && session.opened.contains(path)
    {
        let _ = session.client.did_save(path.as_path(), text);
    }
}

/// Tell the server a document closed and drop its diagnostics.
pub fn did_close(cx: &mut App, path: &VfsPath) {
    {
        let workspace = cx.global_mut::<Workspace>();
        if let Some(session) = session_for(workspace, path) {
            session.opened.remove(path);
            session.versions.remove(path);
            session.pending_opens.retain(|(pending, _)| pending != path);
            let _ = session.client.did_close(path.as_path());
        }
        workspace.diagnostics.clear(path);
    }
    cx.refresh_windows();
}

/// Jump the editor to a diagnostic and open its file.
pub fn open_diagnostic(cx: &mut App, path: &VfsPath, diagnostic: &Diagnostic) {
    let position = ferroide_editor::Position::new(
        diagnostic.range.start.line as usize,
        diagnostic.range.start.character as usize,
    );

    if cx.global_mut::<Workspace>().editor.activate_path(path) {
        jump_to(cx, position);
    } else {
        cx.global_mut::<Workspace>().pending_jump = Some((path.clone(), position));
        workspace::editor::open_project_file(cx, path);
    }
}

/// Place the caret at `position` in the active document.
pub fn jump_to(cx: &mut App, position: ferroide_editor::Position) {
    let workspace = cx.global_mut::<Workspace>();
    if let Some(document) = workspace.editor.active_document_mut() {
        let offset = document.offset_of(position);
        document.set_selection(ferroide_editor::Selection::caret(offset));
    }
    workspace.scroll_to_caret.set(true);
    cx.refresh_windows();
}

/// Tell servers about an edit when the active document changed.
pub fn document_edited(cx: &mut App) {
    let Some((path, text)) = ({
        let workspace = cx.global::<Workspace>();
        workspace.editor.active_document().and_then(|document| {
            let path = document.path()?.clone();
            Some((path, document.text().to_string()))
        })
    }) else {
        return;
    };

    did_change(cx, &path, &text);
}
