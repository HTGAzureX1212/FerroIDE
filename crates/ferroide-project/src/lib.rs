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

use std::{collections::HashSet, io, path::Component, sync::Arc};

pub use ferroide_vfs::FileKind;
use ferroide_vfs::{Vfs, VfsPath};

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

/// A visible project entry and its indentation depth.
#[derive(Clone, Copy, Debug)]
pub struct VisibleEntry<'a> {
    pub depth: usize,
    pub node: &'a ProjectNode,
}

/// An opened project and its view state.
///
/// The VFS is not retained by the snapshot. Pass the same VFS to a future
/// rescan when files change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    root: VfsPath,
    name: String,
    tree: ProjectNode,
    expanded: HashSet<VfsPath>,
    selected: Option<VfsPath>,
}

impl Project {
    /// Scan a project root with [`ScanOptions::default`].
    pub fn scan(vfs: &dyn Vfs, root: VfsPath) -> io::Result<Self> {
        Self::scan_with(vfs, root, &ScanOptions::default())
    }

    /// Scan a project root with explicit options.
    ///
    /// The root must exist and be a directory. Unreadable children are
    /// skipped; an unreadable root is an error.
    pub fn scan_with(vfs: &dyn Vfs, root: VfsPath, options: &ScanOptions) -> io::Result<Self> {
        let metadata = vfs.metadata(&root)?;
        if !metadata.kind.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotADirectory,
                format!("project root is not a directory: {}", root.display()),
            ));
        }

        let name = root
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| root.display().to_string());

        let mut budget = options.max_entries;
        let tree = scan_directory(vfs, root.clone(), name.clone(), 0, options, &mut budget);
        let mut expanded = HashSet::new();
        expanded.insert(root.clone());

        Ok(Self {
            root: root.clone(),
            name,
            tree,
            expanded,
            selected: Some(root),
        })
    }

    pub fn root(&self) -> &VfsPath {
        &self.root
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn tree(&self) -> &ProjectNode {
        &self.tree
    }

    pub fn selected(&self) -> Option<&VfsPath> {
        self.selected.as_ref()
    }

    pub fn selected_node(&self) -> Option<&ProjectNode> {
        self.selected.as_ref().and_then(|path| self.find(path))
    }

    /// Select a node by path. Returns false and leaves the current selection
    /// unchanged when the path is not in the snapshot.
    pub fn select(&mut self, path: &VfsPath) -> bool {
        if self.find(path).is_some() {
            self.selected = Some(path.clone());
            true
        } else {
            false
        }
    }

    pub fn clear_selection(&mut self) {
        self.selected = None;
    }

    pub fn is_expanded(&self, path: &VfsPath) -> bool {
        self.expanded.contains(path)
    }

    /// Expand a directory. Returns false when the path is not a directory in
    /// the snapshot.
    pub fn expand(&mut self, path: &VfsPath) -> bool {
        if self.find(path).is_some_and(ProjectNode::is_dir) {
            self.expanded.insert(path.clone());
            true
        } else {
            false
        }
    }

    /// Collapse a directory. Returns whether it was previously expanded.
    pub fn collapse(&mut self, path: &VfsPath) -> bool {
        self.expanded.remove(path)
    }

    /// Toggle a directory's expansion. Returns false when the path is not a
    /// directory in the snapshot.
    pub fn toggle_expanded(&mut self, path: &VfsPath) -> bool {
        if !self.find(path).is_some_and(ProjectNode::is_dir) {
            return false;
        }

        if !self.expanded.remove(path) {
            self.expanded.insert(path.clone());
        }
        true
    }

    /// Collapse every directory except the root.
    pub fn collapse_all(&mut self) {
        self.expanded.clear();
        self.expanded.insert(self.root.clone());
    }

    /// Flatten the tree into the rows a project view should render.
    ///
    /// The root is always included. Children are included when their parent is
    /// expanded. This is a lazy iterator, so rendering does not allocate a
    /// vector of every visible row.
    pub fn visible_entries(&self) -> VisibleEntries<'_> {
        VisibleEntries::new(self)
    }

    /// Find a node by path.
    ///
    /// Walks only the components below the root instead of searching the
    /// whole tree.
    pub fn find(&self, path: &VfsPath) -> Option<&ProjectNode> {
        let relative = path.as_path().strip_prefix(self.root.as_path()).ok()?;
        let mut node = &self.tree;

        for component in relative.components() {
            let Component::Normal(part) = component else {
                return None;
            };
            node = node
                .children
                .iter()
                .find(|child| child.path.file_name() == Some(part))?;
        }

        Some(node)
    }

    /// Return the path from the root to the selected node, inclusive.
    pub fn breadcrumbs(&self) -> Vec<&ProjectNode> {
        let Some(selected) = self.selected.as_ref() else {
            return Vec::new();
        };
        let Ok(relative) = selected.as_path().strip_prefix(self.root.as_path()) else {
            return Vec::new();
        };

        let mut chain = vec![&self.tree];
        let mut node = &self.tree;

        for component in relative.components() {
            let Component::Normal(part) = component else {
                return Vec::new();
            };
            let Some(child) = node
                .children
                .iter()
                .find(|child| child.path.file_name() == Some(part))
            else {
                return Vec::new();
            };
            chain.push(child);
            node = child;
        }

        chain
    }
}

/// Lazy depth-first iterator over visible project rows.
pub struct VisibleEntries<'a> {
    expanded: &'a HashSet<VfsPath>,
    stack: Vec<(&'a ProjectNode, usize)>,
}

impl<'a> VisibleEntries<'a> {
    fn new(project: &'a Project) -> Self {
        Self {
            expanded: &project.expanded,
            stack: vec![(&project.tree, 0)],
        }
    }
}

impl<'a> Iterator for VisibleEntries<'a> {
    type Item = VisibleEntry<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let (node, depth) = self.stack.pop()?;

        if node.is_dir() && self.expanded.contains(&node.path) {
            self.stack
                .extend(node.children.iter().rev().map(|child| (child, depth + 1)));
        }

        Some(VisibleEntry { depth, node })
    }
}

fn scan_directory(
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

#[cfg(test)]
mod tests {
    use std::fs;

    use ferroide_vfs::{LocalVfs, MemoryVfs, Vfs};

    use super::*;

    fn fixture(name: &str) -> (MemoryVfs, VfsPath) {
        let root = VfsPath::new(
            std::env::temp_dir()
                .join(format!("ferroide-project-{}-{name}", std::process::id()))
                .join(name),
        )
        .expect("absolute fixture root");
        let vfs = MemoryVfs::new(root.clone());
        (vfs, root)
    }

    fn write(vfs: &MemoryVfs, root: &VfsPath, path: &str) {
        let path = root.join(path).expect("join fixture file");
        if let Some(parent) = path.parent() {
            vfs.create_dir_all(&parent).expect("create fixture parent");
        }
        vfs.write(&path, b"").expect("write fixture file");
    }

    fn mkdir(vfs: &MemoryVfs, root: &VfsPath, path: &str) {
        vfs.create_dir_all(&root.join(path).expect("join fixture dir"))
            .expect("create fixture dir");
    }

    #[test]
    fn scans_sorted_tree_and_prunes_heavy_directories() {
        let (vfs, root) = fixture("sorted-tree");
        write(&vfs, &root, "b.txt");
        write(&vfs, &root, "a/x.rs");
        write(&vfs, &root, "a/sub/y.rs");
        write(&vfs, &root, ".gitignore");
        mkdir(&vfs, &root, ".git/objects");
        mkdir(&vfs, &root, "target/debug");

        let project = Project::scan(&vfs, root.clone()).expect("scan project");
        let names: Vec<_> = project
            .tree()
            .children
            .iter()
            .map(|node| node.name.as_ref())
            .collect();

        assert_eq!(names, ["a", "target", ".gitignore", "b.txt"]);
        assert!(
            project
                .find(&root.join(".git").expect("join .git"))
                .is_none()
        );

        let target_path = root.join("target").expect("join target");
        let target = project.find(&target_path).expect("target node");
        assert!(target.is_dir());
        assert!(target.pruned);
        assert!(target.children.is_empty());
    }

    #[test]
    fn expansion_controls_visible_entries() {
        let (vfs, root) = fixture("visible-entries");
        write(&vfs, &root, "a/x.rs");
        write(&vfs, &root, "a/sub/y.rs");

        let mut project = Project::scan(&vfs, root.clone()).expect("scan project");
        let visible: Vec<_> = project
            .visible_entries()
            .map(|entry| entry.node.name.as_ref())
            .collect();
        assert_eq!(visible, ["visible-entries", "a"]);

        let a = root.join("a").expect("join a");
        assert!(project.expand(&a));
        let visible: Vec<_> = project
            .visible_entries()
            .map(|entry| entry.node.name.as_ref())
            .collect();
        assert_eq!(visible, ["visible-entries", "a", "sub", "x.rs"]);

        let sub = a.join("sub").expect("join sub");
        assert!(project.expand(&sub));
        let visible: Vec<_> = project
            .visible_entries()
            .map(|entry| entry.node.name.as_ref())
            .collect();
        assert_eq!(visible, ["visible-entries", "a", "sub", "y.rs", "x.rs"]);

        assert!(project.collapse(&a));
        let visible: Vec<_> = project
            .visible_entries()
            .map(|entry| entry.node.name.as_ref())
            .collect();
        assert_eq!(visible, ["visible-entries", "a"]);

        assert!(project.expand(&a));
        project.collapse_all();
        let visible: Vec<_> = project
            .visible_entries()
            .map(|entry| entry.node.name.as_ref())
            .collect();
        assert_eq!(visible, ["visible-entries", "a"]);
    }

    #[test]
    fn selection_and_breadcrumbs_follow_the_tree() {
        let (vfs, root) = fixture("selection");
        write(&vfs, &root, "a/sub/y.rs");
        write(&vfs, &root, "b.txt");

        let mut project = Project::scan(&vfs, root.clone()).expect("scan project");
        assert_eq!(project.selected(), Some(&root));

        let selected = root.join("a/sub/y.rs").expect("join selected");

        assert!(project.select(&selected));
        assert_eq!(project.selected(), Some(&selected));

        let breadcrumbs: Vec<_> = project
            .breadcrumbs()
            .into_iter()
            .map(|node| node.name.as_ref())
            .collect();
        assert_eq!(breadcrumbs, ["selection", "a", "sub", "y.rs"]);

        assert!(!project.select(&root.join("missing.rs").expect("join missing")));
        assert_eq!(project.selected(), Some(&selected));

        project.clear_selection();
        assert!(project.breadcrumbs().is_empty());
    }

    #[test]
    fn depth_limit_marks_nodes_pruned() {
        let (vfs, root) = fixture("depth-limit");
        write(&vfs, &root, "a/b/c/d.txt");

        let options = ScanOptions {
            max_depth: 2,
            ..ScanOptions::default()
        };
        let project = Project::scan_with(&vfs, root.clone(), &options).expect("scan project");

        let b = project
            .find(&root.join("a/b").expect("join b"))
            .expect("b node");
        assert!(b.is_dir());
        assert!(b.pruned);
        assert!(b.children.is_empty());
        assert!(project.find(&root.join("a/b/c").expect("join c")).is_none());
    }

    #[test]
    fn scans_a_local_directory_through_the_vfs() {
        let root =
            std::env::temp_dir().join(format!("ferroide-project-local-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("src")).expect("create fixture");
        fs::write(root.join("src/main.rs"), "fn main() {}").expect("write fixture");

        let vfs = LocalVfs::new();
        let root = VfsPath::new(&root).expect("absolute fixture root");
        let project = Project::scan(&vfs, root.clone()).expect("scan local project");

        let main = project
            .find(&root.join("src/main.rs").expect("join main"))
            .expect("main.rs");
        assert_eq!(main.name.as_ref(), "main.rs");
        assert_eq!(main.kind, FileKind::File);

        let _ = fs::remove_dir_all(root.as_path());
    }

    #[test]
    fn rejects_non_directory_roots() {
        let (vfs, root) = fixture("non-directory");
        write(&vfs, &root, "file.txt");
        let file = root.join("file.txt").expect("join file");

        let error = Project::scan(&vfs, file).expect_err("file is not a project root");
        assert_eq!(error.kind(), io::ErrorKind::NotADirectory);
    }
}
