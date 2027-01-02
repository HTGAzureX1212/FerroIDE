//! Language server integration.
//!
//! One server runs per language that is present in the project and has an
//! [`LspCommand`]. Messages arrive on a background channel and are handled on
//! the UI thread, which owns all diagnostics and document state.

use std::collections::{HashMap, HashSet};

use ferroide_lsp::{
    Diagnostic, DiagnosticSeverity, LspClient, Message, PublishDiagnostics, client::uri_to_path,
};
use ferroide_vfs::VfsPath;
use gpui_kit::App;
use serde_json::Value;

use crate::workspace::{self, Workspace};

/// State of language server startup, shown in the status bar.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum LspStatus {
    /// No server needed or started yet.
    #[default]
    Idle,
    /// A server process was spawned and is initializing.
    Starting,
    /// At least one server is initialized.
    Running,
    /// Startup failed; the message is shown in the status bar tooltip.
    Failed(String),
}

/// A running language server and its document bookkeeping.
pub struct LspSession {
    client: LspClient,
    language: ferroide_language::LanguageId,
    language_id: String,
    initializing: bool,
    initialized: bool,
    versions: HashMap<VfsPath, i64>,
    opened: HashSet<VfsPath>,
    /// Documents opened before the server finished initializing.
    pending_opens: Vec<(VfsPath, String)>,
}

impl LspSession {
    /// Whether the server process is still alive.
    pub fn is_running(&mut self) -> bool {
        self.client.is_running()
    }
}

/// Diagnostics per file, as last published by a server.
#[derive(Debug, Default)]
pub struct Diagnostics {
    by_file: HashMap<VfsPath, Vec<Diagnostic>>,
}

impl Diagnostics {
    /// Store a file's diagnostics; an empty list removes the entry.
    pub fn set(&mut self, path: VfsPath, diagnostics: Vec<Diagnostic>) {
        if diagnostics.is_empty() {
            self.by_file.remove(&path);
        } else {
            self.by_file.insert(path, diagnostics);
        }
    }

    pub fn clear(&mut self, path: &VfsPath) {
        self.by_file.remove(path);
    }

    pub fn clear_all(&mut self) {
        self.by_file.clear();
    }

    /// Every diagnostic with its file, files in path order.
    pub fn all(&self) -> Vec<(&VfsPath, &Diagnostic)> {
        let mut files: Vec<_> = self.by_file.iter().collect();
        files.sort_by(|a, b| a.0.cmp(b.0));

        files
            .into_iter()
            .flat_map(|(path, diagnostics)| {
                diagnostics.iter().map(move |diagnostic| (path, diagnostic))
            })
            .collect()
    }

    /// Counts of errors and warnings.
    pub fn counts(&self) -> (usize, usize) {
        self.by_file
            .values()
            .flatten()
            .fold((0, 0), |(errors, warnings), diagnostic| {
                match diagnostic.severity() {
                    DiagnosticSeverity::Error => (errors + 1, warnings),
                    DiagnosticSeverity::Warning => (errors, warnings + 1),
                    _ => (errors, warnings),
                }
            })
    }
}

/// Start servers for the languages present in the project.
pub fn start_servers(cx: &mut App) {
    stop_servers(cx);

    let prepared = (|| {
        let workspace = cx.global::<Workspace>();
        let project = workspace.project.as_ref()?;
        let root = project.root().clone();

        // Languages that have file in the project and a server to run.
        let mut languages: Vec<ferroide_language::LanguageId> = project
            .files()
            .map(|file| workspace.languages.language_for_path(file.path.as_path()))
            .collect();
        languages.sort_unstable();
        languages.dedup();

        let languages: Vec<_> = languages
            .into_iter()
            .filter(|id| {
                workspace
                    .languages
                    .descriptor(*id)
                    .is_some_and(|descriptor| descriptor.lsp.is_some())
            })
            .collect();
        Some((root, languages))
    })();

    let Some((root, languages)) = prepared else {
        return;
    };

    if !languages.is_empty() {
        cx.global_mut::<Workspace>().lsp_status = LspStatus::Starting;
    }

    for language in languages {
        if let Err(error) = start_server(cx, &root, language) {
            let message = format!("Language server failed to start: {error}");
            let workspace = cx.global_mut::<Workspace>();
            workspace.editor_error = Some(message.clone());
            workspace.lsp_status = LspStatus::Failed(message);
        }
    }
    cx.refresh_windows();
}

fn start_server(
    cx: &mut App,
    root: &VfsPath,
    language: ferroide_language::LanguageId,
) -> std::io::Result<()> {
    let (command, args, language_id) = {
        let registry = &cx.global::<Workspace>().languages;
        let descriptor = registry.descriptor(language).expect("registered language");
        let lsp = descriptor.lsp.clone().expect("server command");
        (
            lsp.command.clone(),
            lsp.args.clone(),
            descriptor
                .grammar
                .clone()
                .unwrap_or_else(|| descriptor.name.to_lowercase()),
        )
    };

    let command = resolve_server(&command);
    let client = LspClient::start(&command, &args, root.as_path(), "language-server")?;
    let incoming = client.incoming().clone();

    cx.global_mut::<Workspace>().lsp.push(LspSession {
        client,
        language,
        language_id,
        initializing: true,
        initialized: false,
        versions: HashMap::new(),
        opened: HashSet::new(),
        pending_opens: Vec::new(),
    });

    // Handle server messages on the UI thread.
    cx.spawn(async move |cx| {
        while let Ok(message) = incoming.recv().await {
            cx.update(|cx| handle_message(cx, message));
        }
        // The server exited: drop its session so the child is reaped.
        cx.update(|cx| {
            cx.global_mut::<Workspace>()
                .lsp
                .retain_mut(|session| session.is_running());
        });
    })
    .detach();

    Ok(())
}

/// Find a server binary on PATH, falling back to `~/.cargo/bin`.
///
/// Apps launched from the Finder do not inherit a shell's PATH, so the
/// rustup proxies in `~/.cargo/bin` would otherwise be missed.
fn resolve_server(command: &str) -> String {
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            let candidate = dir.join(command);
            if candidate.is_file() {
                return candidate.to_string_lossy().into_owned();
            }
        }
    }

    if let Some(home) = dirs::home_dir() {
        let candidate = home.join(".cargo/bin").join(command);
        if candidate.is_file() {
            return candidate.to_string_lossy().into_owned();
        }
    }

    command.to_string()
}

/// Stop every running server.
pub fn stop_servers(cx: &mut App) {
    let sessions = std::mem::take(&mut cx.global_mut::<Workspace>().lsp);
    for session in sessions {
        session.client.shutdown();
    }
    cx.global_mut::<Workspace>().diagnostics.clear_all();
}

fn handle_message(cx: &mut App, message: Message) {
    match message {
        Message::Response(response) => {
            let session = cx.global_mut::<Workspace>().lsp.iter_mut().find(|session| {
                session.initializing && response.id.as_i64() == Some(session.client.initialize_id())
            });

            if let Some(session) = session {
                session.initializing = false;
                if response.error.is_none() {
                    session.initialized = true;
                    let _ = session.client.send_initialized(&response);
                    cx.global_mut::<Workspace>().lsp_status = LspStatus::Running;
                    open_documents(cx);
                } else {
                    cx.global_mut::<Workspace>().lsp_status =
                        LspStatus::Failed("Language server initialization failed".into());
                }
            }
        }
        Message::Notification(notification) => {
            if notification.method == "textDocument/publishDiagnostics"
                && let Some(params) = notification.params
                && let Ok(published) = serde_json::from_value::<PublishDiagnostics>(params)
                && let Some(path) = uri_to_path(&published.uri)
                && let Ok(path) = VfsPath::new(path)
            {
                cx.global_mut::<Workspace>()
                    .diagnostics
                    .set(path, published.diagnostics);
                cx.refresh_windows();
            }
        }
        Message::Request(request) => {
            // Answer server requests so it never waits on us.
            let result = match request.method.as_str() {
                "workspace/configuration" => {
                    let items = request
                        .params
                        .as_ref()
                        .and_then(|params| params.get("items"))
                        .and_then(Value::as_array)
                        .map(Vec::len)
                        .unwrap_or(0);
                    Value::Array(vec![Value::Null; items])
                }
                _ => Value::Null,
            };

            let workspace = cx.global::<Workspace>();
            for session in &workspace.lsp {
                if session.client.respond(&request, result.clone()).is_ok() {
                    break;
                }
            }
        }
    }
}

/// Send `didOpen` for every open document once a server is ready.
fn open_documents(cx: &mut App) {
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

fn session_for<'a>(workspace: &'a mut Workspace, path: &VfsPath) -> Option<&'a mut LspSession> {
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
