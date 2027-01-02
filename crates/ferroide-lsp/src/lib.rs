//! Language Server Protocol client for FerroIDE.
//!
//! This crate speaks JSON-RPC over a child process's stdio and has no GPUI or
//! VFS dependency, so it can run on a background thread and hand plain
//! messages to the UI thread.
//!
//! - [`message`]: JSON-RPC messages and `Content-Length` framing
//! - [`transport`]: spawns the server and moves bytes on dedicated threads
//! - [`client`]: the request/notification handle used by the application
//! - [`diagnostics`]: the subset of LSP types the IDE consumes

pub mod client;
pub mod diagnostics;
pub mod message;
pub mod transport;

pub use client::LspClient;
pub use diagnostics::{Diagnostic, DiagnosticSeverity, PublishDiagnostics};
pub use message::Message;
