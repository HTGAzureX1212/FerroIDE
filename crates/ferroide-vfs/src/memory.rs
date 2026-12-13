//! In-memory VFS for tests and future overlays.

use std::{
    collections::BTreeMap,
    ffi::OsStr,
    io,
    path::Component,
    sync::{Arc, Mutex, MutexGuard},
};

use crate::{DirEntry, FileKind, Metadata, Vfs, VfsPath};

/// An in-memory VFS rooted at a single absolute path.
///
/// All operations are restricted to the configured root. Parent directories
/// must exist before a file can be written, matching [`crate::LocalVfs`].
#[derive(Clone, Debug)]
pub struct MemoryVfs {
    root: VfsPath,
    nodes: Arc<Mutex<BTreeMap<VfsPath, Node>>>,
}

impl MemoryVfs {
    pub fn new(root: VfsPath) -> Self {
        let nodes = BTreeMap::from([(root.clone(), Node::Directory)]);
        Self {
            root,
            nodes: Arc::new(Mutex::new(nodes)),
        }
    }

    pub fn root(&self) -> &VfsPath {
        &self.root
    }

    fn lock(&self) -> MutexGuard<'_, BTreeMap<VfsPath, Node>> {
        self.nodes
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn ensure_under_root(&self, path: &VfsPath) -> io::Result<()> {
        if path == &self.root || path.as_path().starts_with(self.root.as_path()) {
            Ok(())
        } else {
            Err(permission_denied(path))
        }
    }

    fn insert_directory(&self, path: VfsPath) -> io::Result<()> {
        let mut nodes = self.lock();

        if let Some(node) = nodes.get(&path) {
            return match node {
                Node::Directory => Ok(()),
                Node::File(_) => Err(already_exists(&path)),
            };
        }

        let parent = path
            .parent()
            .ok_or_else(|| invalid_input(&path, "cannot create the filesystem root"))?;
        match nodes.get(&parent) {
            Some(Node::Directory) => {}
            Some(Node::File(_)) => return Err(not_a_directory(&parent)),
            None => return Err(not_found(&parent)),
        }

        nodes.insert(path, Node::Directory);
        Ok(())
    }
}

impl Vfs for MemoryVfs {
    fn read(&self, path: &VfsPath) -> io::Result<Vec<u8>> {
        self.ensure_under_root(path)?;
        let nodes = self.lock();

        match nodes.get(path) {
            Some(Node::File(bytes)) => Ok(bytes.clone()),
            Some(Node::Directory) => Err(is_a_directory(path)),
            None => Err(not_found(path)),
        }
    }

    fn write(&self, path: &VfsPath, bytes: &[u8]) -> io::Result<()> {
        self.ensure_under_root(path)?;
        if path == &self.root {
            return Err(is_a_directory(path));
        }

        let parent = path
            .parent()
            .ok_or_else(|| invalid_input(path, "cannot write to the filesystem root"))?;
        let mut nodes = self.lock();

        match nodes.get(&parent) {
            Some(Node::Directory) => {}
            Some(Node::File(_)) => return Err(not_a_directory(&parent)),
            None => return Err(not_found(&parent)),
        }

        if matches!(nodes.get(path), Some(Node::Directory)) {
            return Err(is_a_directory(path));
        }

        nodes.insert(path.clone(), Node::File(bytes.to_vec()));
        Ok(())
    }

    fn metadata(&self, path: &VfsPath) -> io::Result<Metadata> {
        self.ensure_under_root(path)?;
        let nodes = self.lock();

        match nodes.get(path) {
            Some(node) => Ok(Metadata {
                kind: node.kind(),
                len: node.len(),
                modified: None,
            }),
            None => Err(not_found(path)),
        }
    }

    fn read_dir(&self, path: &VfsPath) -> io::Result<Vec<DirEntry>> {
        self.ensure_under_root(path)?;
        let nodes = self.lock();

        match nodes.get(path) {
            Some(Node::Directory) => {}
            Some(Node::File(_)) => return Err(not_a_directory(path)),
            None => return Err(not_found(path)),
        }

        let mut entries = Vec::new();
        // Path ordering is component-wise, so every descendant of `path` is
        // contiguous right after it. Stop at the first key outside the prefix
        // instead of scanning the whole tree.
        for (entry_path, node) in nodes.range(path.clone()..) {
            if entry_path == path {
                continue;
            }
            if !entry_path.as_path().starts_with(path.as_path()) {
                break;
            }
            if entry_path.as_path().parent() != Some(path.as_path()) {
                continue;
            }

            entries.push(DirEntry {
                name: entry_path
                    .file_name()
                    .map(OsStr::to_os_string)
                    .unwrap_or_default(),
                path: entry_path.clone(),
                kind: node.kind(),
            });
        }

        Ok(entries)
    }

    fn create_dir_all(&self, path: &VfsPath) -> io::Result<()> {
        self.ensure_under_root(path)?;
        self.insert_directory(self.root.clone())?;

        let relative = path
            .as_path()
            .strip_prefix(self.root.as_path())
            .map_err(|_| permission_denied(path))?;
        let mut current = self.root.clone();

        for component in relative.components() {
            if let Component::Normal(part) = component {
                current = current.join(part)?;
                self.insert_directory(current.clone())?;
            }
        }

        Ok(())
    }
}

#[derive(Clone, Debug)]
enum Node {
    File(Vec<u8>),
    Directory,
}

impl Node {
    fn kind(&self) -> FileKind {
        match self {
            Self::File(_) => FileKind::File,
            Self::Directory => FileKind::Directory,
        }
    }

    fn len(&self) -> u64 {
        match self {
            Self::File(bytes) => bytes.len() as u64,
            Self::Directory => 0,
        }
    }
}

fn not_found(path: &VfsPath) -> io::Error {
    io::Error::new(
        io::ErrorKind::NotFound,
        format!("no such file or directory: {}", path.display()),
    )
}

fn not_a_directory(path: &VfsPath) -> io::Error {
    io::Error::new(
        io::ErrorKind::NotADirectory,
        format!("not a directory: {}", path.display()),
    )
}

fn is_a_directory(path: &VfsPath) -> io::Error {
    io::Error::new(
        io::ErrorKind::IsADirectory,
        format!("is a directory: {}", path.display()),
    )
}

fn already_exists(path: &VfsPath) -> io::Error {
    io::Error::new(
        io::ErrorKind::AlreadyExists,
        format!("already exists: {}", path.display()),
    )
}

fn permission_denied(path: &VfsPath) -> io::Error {
    io::Error::new(
        io::ErrorKind::PermissionDenied,
        format!("path is outside the VFS root: {}", path.display()),
    )
}

fn invalid_input(path: &VfsPath, message: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("{message}: {}", path.display()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> (MemoryVfs, VfsPath, VfsPath) {
        let root = VfsPath::new(
            std::env::temp_dir().join(format!("ferroide-vfs-memory-{}-{name}", std::process::id())),
        )
        .expect("absolute fixture root");
        let outside = VfsPath::new(std::env::temp_dir()).expect("temp dir");
        (MemoryVfs::new(root.clone()), root, outside)
    }

    #[test]
    fn creates_directories_and_files() {
        let (vfs, root, _) = fixture("create");
        let src = root.join("src").expect("join src");
        let main = src.join("main.rs").expect("join main");

        vfs.create_dir_all(&src).expect("create dirs");
        vfs.write(&main, b"fn main() {}").expect("write file");

        assert_eq!(vfs.read(&main).expect("read file"), b"fn main() {}");

        let metadata = vfs.metadata(&main).expect("file metadata");
        assert_eq!(metadata.kind, FileKind::File);
        assert_eq!(metadata.len, 12);
        assert_eq!(metadata.modified, None);

        let metadata = vfs.metadata(&src).expect("dir metadata");
        assert_eq!(metadata.kind, FileKind::Directory);
    }

    #[test]
    fn read_dir_returns_direct_children() {
        let (vfs, root, _) = fixture("read-dir");
        let src = root.join("src").expect("join src");
        let nested = src.join("nested").expect("join nested");
        let readme = root.join("README.md").expect("join readme");

        vfs.create_dir_all(&nested).expect("create dirs");
        vfs.write(&readme, b"# readme").expect("write readme");

        let entries = vfs.read_dir(&root).expect("read root");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name, "README.md");
        assert_eq!(entries[0].kind, FileKind::File);
        assert_eq!(entries[1].name, "src");
        assert_eq!(entries[1].kind, FileKind::Directory);
    }

    #[test]
    fn read_dir_stops_at_the_prefix_boundary() {
        let (vfs, root, _) = fixture("read-dir-prefix");
        let src = root.join("src").expect("join src");
        let src2 = root.join("src2").expect("join src2");

        vfs.create_dir_all(&src.join("nested").expect("join nested"))
            .expect("create nested");
        vfs.create_dir_all(&src2).expect("create src2");
        vfs.write(&src.join("main.rs").expect("join main"), b"")
            .expect("write main");

        let entries = vfs.read_dir(&src).expect("read src");
        let names: Vec<_> = entries
            .iter()
            .map(|entry| entry.name.to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["main.rs", "nested"]);

        let entries = vfs.read_dir(&root).expect("read root");
        let names: Vec<_> = entries
            .iter()
            .map(|entry| entry.name.to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["src", "src2"]);
    }

    #[test]
    fn missing_parents_are_not_created_implicitly() {
        let (vfs, root, _) = fixture("missing-parent");
        let file = root.join("missing/file.rs").expect("join file");

        let error = vfs.write(&file, b"").expect_err("missing parent");
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn directory_operations_report_the_right_errors() {
        let (vfs, root, _) = fixture("errors");

        let error = vfs.read(&root).expect_err("read directory");
        assert_eq!(error.kind(), io::ErrorKind::IsADirectory);

        let error = vfs.write(&root, b"").expect_err("write filesystem root");
        assert_eq!(error.kind(), io::ErrorKind::IsADirectory);
    }

    #[test]
    fn paths_outside_the_root_are_rejected() {
        let (vfs, _, outside) = fixture("outside");

        let error = vfs.metadata(&outside).expect_err("outside root");
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    }

    #[test]
    fn clones_share_the_same_tree() {
        let (vfs, root, _) = fixture("clone");
        let clone = vfs.clone();
        let file = root.join("file.txt").expect("join file");

        clone.create_dir_all(&root).expect("create root");
        clone.write(&file, b"shared").expect("write via clone");

        assert_eq!(vfs.read(&file).expect("read via original"), b"shared");
    }
}
