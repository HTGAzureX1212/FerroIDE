//! Diagnostics published by language servers, keyed by file.

use std::collections::HashMap;

use ferroide_lsp::{Diagnostic, DiagnosticSeverity};
use ferroide_vfs::VfsPath;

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
