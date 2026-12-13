//! Project model for FerroIDE.
//!
//! This crate is pure data and filesystem code. It does not depend on GPUI, so
//! it can be scanned on a background executor and moved to the UI thread as a
//! complete snapshot.
//!
//! Scanning goes through [`ferroide_vfs::Vfs`], not `std::fs`, so the model can
//! be tested with an in-memory filesystem and later support remote or overlay
//! backends.
//!
//! A snapshot is intentionally eager: the tree, expansion set, and selection
//! are owned by [`Project`]. Directories that are too deep, too large, or in
//! [`ScanOptions::shallow_names`] are retained as nodes but marked
//! [`ProjectNode::pruned`] instead of being walked.
//!
//! - [`node`]: tree node types
//! - [`scan`]: VFS directory walking and scan limits
//! - [`project`]: the project snapshot, expansion, and selection

mod node;
mod project;
mod scan;

pub use ferroide_vfs::FileKind;
pub use node::{ProjectNode, VisibleEntry};
pub use project::{Project, VisibleEntries};
pub use scan::ScanOptions;
