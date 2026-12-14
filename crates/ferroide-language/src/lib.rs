//! Language registry for FerroIDE.
//!
//! Pure data with no GPUI or VFS dependency, so it can be built at startup on
//! any thread and read from the UI thread.
//!
//! Built-in languages are registered through the same API a plugin will use:
//! a [`LanguageDescriptor`] declares file matching, comment syntax, grammar
//! key, and optional LSP command. `Rust` is the first built-in.

mod descriptor;
mod id;
mod registry;

pub mod builtin;

pub use descriptor::{LanguageDescriptor, LspCommand};
pub use id::LanguageId;
pub use registry::LanguageRegistry;
