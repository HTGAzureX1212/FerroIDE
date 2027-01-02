//! Language server integration.
//!
//! One server runs per language that is present in the project and has an
//! [`LspCommand`](ferroide_language::LspCommand). Messages arrive on a
//! background channel and are handled on the UI thread, which owns all
//! diagnostics and document state.
//!
//! - [`diagnostics`]: the diagnostics store and its counts
//! - [`documents`]: document sync (`didOpen`/`didChange`/`didSave`/`didClose`)
//!   and navigation to diagnostics

pub mod diagnostics;
pub mod documents;

use std::collections::{HashMap, HashSet};

pub use diagnostics::Diagnostics;
pub use documents::*;
use ferroide_language::LanguageId;
use ferroide_lsp::{LspClient, Message, PublishDiagnostics, client::uri_to_path};
use ferroide_vfs::VfsPath;
use gpui_kit::App;
use serde_json::Value;

use self::documents::open_documents;
use crate::workspace::Workspace;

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
    language: LanguageId,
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
                    let _ = session.client.send_initialized();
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
