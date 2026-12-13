//! Directory scanning for a project tree.
//!
//! Runs through the VFS so it can execute on a background executor.

use std::{collections::HashSet, sync::Arc};

use ferroide_vfs::{FileKind, Vfs, VfsPath};

use crate::ProjectNode;

/// Rules for a project tree scan.
#[derive(Clone, Debug)]
pub struct ScanOptions {
    /// Maximum directory depth below the project root.
    pub max_depth: usize,
    /// Maximum number of entries to keep in the snapshot.
    pub max_entries: usize,
    /// Entry names that are omitted entirely.
    pub hidden_names: HashSet<String>,
    /// Directory names that are retained but never walked.
    pub shallow_names: HashSet<String>,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            max_depth: 32,
            max_entries: 20_000,
            hidden_names: [".git", ".DS_Store"]
                .into_iter()
                .map(String::from)
                .collect(),
            shallow_names: ["target", "node_modules", "dist", "build"]
                .into_iter()
                .map(String::from)
                .collect(),
        }
    }
}

pub(crate) fn scan_directory(
    vfs: &dyn Vfs,
    path: VfsPath,
    name: String,
    depth: usize,
    options: &ScanOptions,
    budget: &mut usize,
) -> ProjectNode {
    let mut node = ProjectNode {
        name: Arc::from(name),
        path,
        kind: FileKind::Directory,
        children: Vec::new(),
        pruned: false,
    };

    if depth >= options.max_depth
        || *budget == 0
        || options.shallow_names.contains(node.name.as_ref())
    {
        node.pruned = true;
        return node;
    }

    let mut entries = match vfs.read_dir(&node.path) {
        Ok(entries) => entries,
        Err(_) => {
            node.pruned = true;
            return node;
        }
    };

    entries.retain(|entry| {
        !options
            .hidden_names
            .contains(entry.name.to_string_lossy().as_ref())
    });
    // Compute the display name and its lowercase sort key once per entry.
    // Doing this inside the comparator allocated on every comparison.
    let mut entries: Vec<_> = entries
        .into_iter()
        .map(|entry| {
            let name = entry.name.to_string_lossy().into_owned();
            let sort_key = name.to_lowercase();
            (entry.kind, name, sort_key, entry.path)
        })
        .collect();
    entries.sort_by(|a, b| {
        b.0.is_dir()
            .cmp(&a.0.is_dir())
            .then_with(|| a.2.cmp(&b.2))
            .then_with(|| a.1.cmp(&b.1))
    });

    for (kind, child_name, _, child_path) in entries {
        if *budget == 0 {
            node.pruned = true;
            break;
        }
        *budget -= 1;

        if kind.is_dir() {
            node.children.push(scan_directory(
                vfs,
                child_path,
                child_name,
                depth + 1,
                options,
                budget,
            ));
        } else {
            node.children.push(ProjectNode {
                name: Arc::from(child_name),
                path: child_path,
                kind,
                children: Vec::new(),
                pruned: false,
            });
        }
    }

    node
}
