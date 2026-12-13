//! Editor model for FerroIDE.
//!
//! This crate is pure data: no GPUI, no window, no rendering. It owns text
//! buffers, selections, documents backed by [`ferroide_vfs::Vfs`], and the set
//! of open tabs.
//!
//! The UI thread keeps an [`EditorState`] in GPUI global state. File reads and
//! writes happen on the background executor through the VFS, and only plain
//! text or [`Document`] snapshots cross back to the UI thread.

mod buffer;
mod document;
mod editor;
mod history;
mod language;
mod line_index;
mod position;
mod selection;

pub use buffer::{TextBuffer, clamp_char_boundary};
pub use document::{Document, LineEnding, MAX_FILE_SIZE, Motion};
pub use editor::{DocumentId, EditorState, Tab};
pub use history::{Edit, EditKind, History};
pub use language::LanguageId;
pub use line_index::LineIndex;
pub use position::{Offset, Position};
pub use selection::Selection;
