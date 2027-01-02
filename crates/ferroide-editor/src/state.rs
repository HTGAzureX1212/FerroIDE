//! Open documents and tabs.

use std::collections::{HashMap, HashSet};

use ferroide_vfs::VfsPath;

use crate::Document;

/// Stable identity for an open document.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DocumentId(u64);

impl DocumentId {
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// How long a tab stays when another file is opened from the tree.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabKind {
    /// A single transient tab, replaced by the next preview open and pinned
    /// by editing.
    #[default]
    Preview,
    /// Stays until closed.
    Pinned,
}

/// One tab in the editor, pointing at an open document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tab {
    id: DocumentId,
    kind: TabKind,
}

impl Tab {
    pub const fn id(self) -> DocumentId {
        self.id
    }

    pub const fn kind(self) -> TabKind {
        self.kind
    }

    pub const fn is_preview(self) -> bool {
        matches!(self.kind, TabKind::Preview)
    }
}

/// The set of open documents, their tab order, and the active one.
#[derive(Debug, Default)]
pub struct EditorState {
    documents: HashMap<DocumentId, Document>,
    tabs: Vec<Tab>,
    active: Option<DocumentId>,
    /// Most recently active first-order: the last entry is the active tab.
    recent: Vec<DocumentId>,
    /// Paths with a load in flight.
    pending: HashSet<VfsPath>,
    next_id: u64,
}

impl EditorState {
    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    pub fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }

    pub fn active_id(&self) -> Option<DocumentId> {
        self.active
    }

    pub fn document(&self, id: DocumentId) -> Option<&Document> {
        self.documents.get(&id)
    }

    pub fn document_mut(&mut self, id: DocumentId) -> Option<&mut Document> {
        self.documents.get_mut(&id)
    }

    pub fn active_document(&self) -> Option<&Document> {
        self.active.and_then(|id| self.document(id))
    }

    pub fn active_document_mut(&mut self) -> Option<&mut Document> {
        let id = self.active?;
        self.document_mut(id)
    }

    pub fn has_dirty(&self) -> bool {
        self.documents.values().any(Document::is_dirty)
    }

    /// Ids of documents with unsaved changes, in tab order.
    pub fn dirty_documents(&self) -> Vec<DocumentId> {
        self.tabs
            .iter()
            .filter(|tab| {
                self.document(tab.id)
                    .is_some_and(|document| document.is_dirty())
            })
            .map(|tab| tab.id)
            .collect()
    }

    pub fn find_by_path(&self, path: &VfsPath) -> Option<DocumentId> {
        self.documents
            .iter()
            .find_map(|(id, document)| (document.path() == Some(path)).then_some(*id))
    }

    /// Add a pinned document, or focus it if its path is already open.
    pub fn open(&mut self, document: Document) -> DocumentId {
        self.open_with_kind(document, TabKind::Pinned)
    }

    /// Open a document in the transient preview tab.
    ///
    /// If the file is already open it is focused. Otherwise it replaces an
    /// existing preview tab when that tab has no unsaved changes, keeping its
    /// position; a modified preview is pinned first.
    pub fn open_preview(&mut self, document: Document) -> DocumentId {
        if let Some(path) = document.path()
            && let Some(existing) = self.find_by_path(path)
        {
            self.activate(existing);
            return existing;
        }

        let slot = self
            .tabs
            .iter()
            .position(|tab| tab.is_preview())
            .filter(|slot| {
                let id = self.tabs[*slot].id;
                let clean = self
                    .document(id)
                    .is_none_or(|document| !document.is_dirty());
                if !clean {
                    self.tabs[*slot].kind = TabKind::Pinned;
                }
                clean
            });

        let id = DocumentId(self.next_id);
        self.next_id += 1;
        self.documents.insert(id, document);

        match slot {
            Some(index) => {
                let old = self.tabs[index].id;
                self.tabs[index] = Tab {
                    id,
                    kind: TabKind::Preview,
                };
                self.documents.remove(&old);
                self.recent.retain(|recent| *recent != old);
            }
            None => self.tabs.push(Tab {
                id,
                kind: TabKind::Preview,
            }),
        }

        self.activate(id);
        id
    }

    fn open_with_kind(&mut self, document: Document, kind: TabKind) -> DocumentId {
        if let Some(path) = document.path()
            && let Some(existing) = self.find_by_path(path)
        {
            self.activate(existing);
            return existing;
        }

        let id = DocumentId(self.next_id);
        self.next_id += 1;
        self.documents.insert(id, document);
        self.tabs.push(Tab { id, kind });
        self.activate(id);
        id
    }

    /// Pin the active tab, e.g. after editing a preview.
    ///
    /// Returns whether a preview was pinned.
    pub fn pin_active(&mut self) -> bool {
        let Some(id) = self.active else {
            return false;
        };

        if let Some(tab) = self
            .tabs
            .iter_mut()
            .find(|tab| tab.id == id && tab.is_preview())
        {
            tab.kind = TabKind::Pinned;
            true
        } else {
            false
        }
    }

    /// Index of the active tab, for scrolling it into view.
    pub fn active_index(&self) -> Option<usize> {
        let active = self.active?;
        self.tabs.iter().position(|tab| tab.id == active)
    }

    pub fn activate(&mut self, id: DocumentId) -> bool {
        if !self.tabs.iter().any(|tab| tab.id == id) {
            return false;
        }

        self.active = Some(id);
        self.recent.retain(|recent| *recent != id);
        self.recent.push(id);
        true
    }

    pub fn activate_path(&mut self, path: &VfsPath) -> bool {
        self.find_by_path(path).is_some_and(|id| self.activate(id))
    }

    pub fn close(&mut self, id: DocumentId) {
        let was_active = self.active == Some(id);

        self.tabs.retain(|tab| tab.id != id);
        self.documents.remove(&id);
        self.recent.retain(|recent| *recent != id);

        if was_active {
            self.active = self
                .recent
                .last()
                .copied()
                .filter(|id| self.tabs.iter().any(|tab| tab.id == *id))
                .or_else(|| self.tabs.first().map(|tab| tab.id));
        }
    }

    pub fn close_all(&mut self) {
        self.documents.clear();
        self.tabs.clear();
        self.active = None;
        self.recent.clear();
    }

    pub fn next_tab(&mut self) {
        self.cycle(1);
    }

    pub fn prev_tab(&mut self) {
        self.cycle(-1);
    }

    /// Mark a path as loading. Returns false if it is already pending.
    pub fn mark_pending(&mut self, path: &VfsPath) -> bool {
        self.pending.insert(path.clone())
    }

    pub fn clear_pending(&mut self, path: &VfsPath) {
        self.pending.remove(path);
    }

    pub fn is_pending(&self, path: &VfsPath) -> bool {
        self.pending.contains(path)
    }

    fn cycle(&mut self, step: isize) {
        let len = self.tabs.len();
        if len == 0 {
            return;
        }

        let current = self
            .active
            .and_then(|id| self.tabs.iter().position(|tab| tab.id == id))
            .unwrap_or(0);
        let next = (current as isize + step).rem_euclid(len as isize) as usize;
        self.activate(self.tabs[next].id);
    }
}

#[cfg(test)]
mod tests {
    use ferroide_vfs::{MemoryVfs, Vfs};

    use super::*;

    fn fixture(name: &str) -> (MemoryVfs, VfsPath) {
        let root = VfsPath::new(std::env::temp_dir().join(format!(
            "ferroide-editor-tabs-{}-{name}",
            std::process::id()
        )))
        .expect("absolute fixture root");
        let vfs = MemoryVfs::new(root.clone());
        vfs.create_dir_all(&root).expect("create fixture root");
        (vfs, root)
    }

    fn document(vfs: &MemoryVfs, root: &VfsPath, name: &str) -> Document {
        let path = root.join(name).expect("join fixture file");
        vfs.write(&path, b"content").expect("write fixture file");
        Document::load(vfs, path).expect("load document")
    }

    #[test]
    fn opening_the_same_path_focuses_the_existing_tab() {
        let (vfs, root) = fixture("dedupe");
        let mut editor = EditorState::default();

        let first = editor.open(document(&vfs, &root, "a.rs"));
        let second = editor.open(document(&vfs, &root, "a.rs"));

        assert_eq!(first, second);
        assert_eq!(editor.tabs().len(), 1);
        assert_eq!(editor.active_id(), Some(first));
    }

    #[test]
    fn closes_to_the_most_recently_active_tab() {
        let (vfs, root) = fixture("close");
        let mut editor = EditorState::default();

        let a = editor.open(document(&vfs, &root, "a.rs"));
        let b = editor.open(document(&vfs, &root, "b.rs"));
        let c = editor.open(document(&vfs, &root, "c.rs"));
        assert_eq!(editor.active_id(), Some(c));

        editor.activate(a);
        editor.close(c);
        assert_eq!(editor.active_id(), Some(a));

        editor.close(a);
        assert_eq!(editor.active_id(), Some(b));

        editor.close(b);
        assert_eq!(editor.active_id(), None);
        assert!(editor.is_empty());
    }

    #[test]
    fn cycles_through_tabs() {
        let (vfs, root) = fixture("cycle");
        let mut editor = EditorState::default();

        let a = editor.open(document(&vfs, &root, "a.rs"));
        let b = editor.open(document(&vfs, &root, "b.rs"));
        let c = editor.open(document(&vfs, &root, "c.rs"));

        editor.next_tab();
        assert_eq!(editor.active_id(), Some(a));
        editor.prev_tab();
        assert_eq!(editor.active_id(), Some(c));

        editor.activate(b);
        editor.next_tab();
        assert_eq!(editor.active_id(), Some(c));
    }

    #[test]
    fn pending_paths_are_tracked_once() {
        let (_, root) = fixture("pending");
        let path = root.join("a.rs").expect("join path");
        let mut editor = EditorState::default();

        assert!(editor.mark_pending(&path));
        assert!(!editor.mark_pending(&path));
        assert!(editor.is_pending(&path));

        editor.clear_pending(&path);
        assert!(!editor.is_pending(&path));
    }

    #[test]
    fn close_all_resets_the_editor() {
        let (vfs, root) = fixture("close-all");
        let mut editor = EditorState::default();
        editor.open(document(&vfs, &root, "a.rs"));
        editor.open(document(&vfs, &root, "b.rs"));

        editor.close_all();

        assert!(editor.is_empty());
        assert_eq!(editor.active_id(), None);
        assert!(editor.active_document().is_none());
    }

    #[test]
    fn preview_tabs_are_replaced_until_pinned() {
        let (vfs, root) = fixture("preview");
        let mut editor = EditorState::default();

        let a = editor.open_preview(document(&vfs, &root, "a.rs"));
        let b = editor.open_preview(document(&vfs, &root, "b.rs"));

        assert_eq!(
            editor.tabs().len(),
            1,
            "the second preview replaced the first"
        );
        assert_ne!(a, b);
        assert_eq!(editor.tabs()[0].id(), b);
        assert!(editor.tabs()[0].is_preview());
        assert!(editor.document(a).is_none());
        assert_eq!(editor.active_id(), Some(b));

        assert!(editor.pin_active());
        assert!(!editor.tabs()[0].is_preview());

        editor.open_preview(document(&vfs, &root, "c.rs"));
        assert_eq!(editor.tabs().len(), 2, "a pinned tab is never replaced");
    }

    #[test]
    fn opening_an_open_file_does_not_duplicate_it() {
        let (vfs, root) = fixture("preview-dedupe");
        let mut editor = EditorState::default();

        let a = editor.open(document(&vfs, &root, "a.rs"));
        let again = editor.open_preview(document(&vfs, &root, "a.rs"));

        assert_eq!(a, again);
        assert_eq!(editor.tabs().len(), 1);
    }
}
