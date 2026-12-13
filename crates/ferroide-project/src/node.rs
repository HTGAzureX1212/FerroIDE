//! Project tree node types.

use std::sync::Arc;

use ferroide_vfs::{FileKind, VfsPath};

/// One entry in the scanned project tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectNode {
    /// Shared so tree rows can clone it into a text element for free.
    pub name: Arc<str>,
    pub path: VfsPath,
    pub kind: FileKind,
    pub children: Vec<ProjectNode>,
    /// The node is shown, but its children were not scanned.
    ///
    /// This is set for `target`, `node_modules`, depth limits, and entry
    /// budgets so a large repository cannot stall the scan.
    pub pruned: bool,
}

impl ProjectNode {
    pub fn is_dir(&self) -> bool {
        self.kind.is_dir()
    }
}

/// A visible project entry and its indentation depth.
#[derive(Clone, Copy, Debug)]
pub struct VisibleEntry<'a> {
    pub depth: usize,
    pub node: &'a ProjectNode,
}
