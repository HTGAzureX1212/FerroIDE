//! The request/notification handle used by the application.

use std::{io, path::Path};

use serde_json::{Value, json};
use url::Url;

use crate::{
    message::{Message, Request, Response},
    transport::Transport,
};

/// A running language server.
pub struct LspClient {
    transport: Transport,
    next_id: i64,
    initialize_id: i64,
}

impl LspClient {
    /// Spawn and initialize a server for `root`.
    ///
    /// Sends `initialize` and returns immediately; the response arrives on
    /// [`Self::incoming`], and the caller answers it with
    /// [`Self::send_initialized`].
    pub fn start(
        command: &str,
        args: &[String],
        root: &Path,
        label: &'static str,
    ) -> io::Result<Self> {
        let transport = Transport::spawn(command, args, root, label)?;
        let mut client = Self {
            transport,
            next_id: 1,
            initialize_id: 0,
        };

        let root_uri = path_to_uri(root);
        client.initialize_id = client.request(
            "initialize",
            json!({
                "processId": std::process::id(),
                "rootUri": root_uri,
                "workspaceFolders": root_uri.map(|uri| [json!({
                    "uri": uri,
                    "name": root.file_name().map(|name| name.to_string_lossy()).unwrap_or_default(),
                })]),
                "clientInfo": { "name": "FerroIDE" },
                "capabilities": {
                    "textDocument": {
                        "synchronization": {
                            "dynamicRegistration": false,
                            "didSave": true,
                        },
                        "publishDiagnostics": {
                            "relatedInformation": true,
                        },
                    },
                    "workspace": {
                        "workspaceFolders": true,
                        "configuration": true,
                    },
                    "window": {
                        "workDoneProgress": true,
                    },
                    "general": {
                        "positionEncodings": ["utf-16"],
                    },
                },
            }),
        )?;

        Ok(client)
    }

    /// Whether the server process is still running.
    pub fn is_running(&mut self) -> bool {
        self.transport.is_running()
    }

    /// Id of the `initialize` request this client sent.
    pub fn initialize_id(&self) -> i64 {
        self.initialize_id
    }

    /// Messages from the server.
    pub fn incoming(&self) -> &async_channel::Receiver<Message> {
        &self.transport.incoming
    }

    /// Send a request and return its id.
    pub fn request(&mut self, method: &str, params: Value) -> io::Result<i64> {
        let id = self.next_id;
        self.next_id += 1;
        self.transport
            .send(&Message::request(id, method, Some(params)))?;
        Ok(id)
    }

    /// Send a notification.
    pub fn notify(&self, method: &str, params: Value) -> io::Result<()> {
        self.transport
            .send(&Message::notification(method, Some(params)))
    }

    /// Answer a request from the server.
    pub fn respond(&self, request: &Request, result: Value) -> io::Result<()> {
        self.transport.send(&Message::Response(Response {
            id: Value::from(request.id),
            result: Some(result),
            error: None,
        }))
    }

    /// Announce readiness after a successful `initialize` response.
    pub fn send_initialized(&self) -> io::Result<()> {
        self.notify("initialized", json!({}))
    }

    /// Tell the server a document opened, with its full text.
    pub fn did_open(&self, path: &Path, language_id: &str, text: &str) -> io::Result<()> {
        self.notify(
            "textDocument/didOpen",
            json!({
                "textDocument": {
                    "uri": path_to_uri(path),
                    "languageId": language_id,
                    "version": 1,
                    "text": text,
                }
            }),
        )
    }

    /// Send the full new text of an open document (full sync).
    pub fn did_change(&self, path: &Path, version: i64, text: &str) -> io::Result<()> {
        self.notify(
            "textDocument/didChange",
            json!({
                "textDocument": { "uri": path_to_uri(path), "version": version },
                "contentChanges": [{ "text": text }],
            }),
        )
    }

    /// Tell the server a document was saved.
    pub fn did_save(&self, path: &Path, text: &str) -> io::Result<()> {
        self.notify(
            "textDocument/didSave",
            json!({
                "textDocument": { "uri": path_to_uri(path) },
                "text": text,
            }),
        )
    }

    /// Tell the server a document closed.
    pub fn did_close(&self, path: &Path) -> io::Result<()> {
        self.notify(
            "textDocument/didClose",
            json!({ "textDocument": { "uri": path_to_uri(path) } }),
        )
    }

    /// Ask the server to shut down, then stop the process.
    pub fn shutdown(mut self) {
        // LSP expects a `shutdown` request followed by an `exit` notification.
        let _ = self.request("shutdown", Value::Null);
        let _ = self.notify("exit", Value::Null);
        self.transport.shutdown();
    }
}

/// A `file://` URI for a path.
pub fn path_to_uri(path: &Path) -> Option<String> {
    Url::from_file_path(path).ok().map(|url| url.to_string())
}

/// The path a `file://` URI points at.
pub fn uri_to_path(uri: &str) -> Option<std::path::PathBuf> {
    Url::parse(uri).ok()?.to_file_path().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uris_round_trip() {
        let path = std::env::temp_dir().join("a b/c.rs");
        let uri = path_to_uri(&path).expect("uri");
        assert!(uri.starts_with("file://"));
        assert_eq!(uri_to_path(&uri), Some(path));
    }
}
