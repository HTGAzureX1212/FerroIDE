//! Real-filesystem VFS.

use std::{fs, io};

use crate::{DirEntry, FileKind, Metadata, Vfs, VfsPath};

/// A VFS backed by the local filesystem.
#[derive(Clone, Copy, Debug, Default)]
pub struct LocalVfs;

impl LocalVfs {
    pub const fn new() -> Self {
        Self
    }
}

impl Vfs for LocalVfs {
    fn read(&self, path: &VfsPath) -> io::Result<Vec<u8>> {
        fs::read(path.as_path())
    }

    fn write(&self, path: &VfsPath, bytes: &[u8]) -> io::Result<()> {
        fs::write(path.as_path(), bytes)
    }

    fn metadata(&self, path: &VfsPath) -> io::Result<Metadata> {
        fs::metadata(path.as_path()).map(|metadata| Metadata {
            kind: kind_from(metadata.file_type()),
            len: metadata.len(),
            modified: metadata.modified().ok(),
        })
    }

    fn read_dir(&self, path: &VfsPath) -> io::Result<Vec<DirEntry>> {
        let mut entries = Vec::new();

        for entry in fs::read_dir(path.as_path())? {
            let entry = entry?;
            let entry_path = VfsPath::new(entry.path())?;
            let kind = kind_from(entry.file_type()?);

            entries.push(DirEntry {
                path: entry_path,
                name: entry.file_name(),
                kind,
            });
        }

        Ok(entries)
    }

    fn create_dir_all(&self, path: &VfsPath) -> io::Result<()> {
        fs::create_dir_all(path.as_path())
    }
}

fn kind_from(file_type: fs::FileType) -> FileKind {
    if file_type.is_dir() {
        FileKind::Directory
    } else if file_type.is_file() {
        FileKind::File
    } else if file_type.is_symlink() {
        FileKind::Symlink
    } else {
        FileKind::Other
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn fixture(name: &str) -> (LocalVfs, VfsPath, std::path::PathBuf) {
        let root = std::env::temp_dir().join(format!("ferroide-vfs-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("create fixture");
        let path = VfsPath::new(&root).expect("absolute fixture root");
        (LocalVfs, path, root)
    }

    fn cleanup(root: std::path::PathBuf) {
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn reads_writes_and_reports_metadata() {
        let (vfs, root, raw_root) = fixture("read-write");
        let src = root.join("src").expect("join src");
        let main = src.join("main.rs").expect("join main");

        vfs.create_dir_all(&src).expect("create src");
        vfs.write(&main, b"fn main() {}\n").expect("write file");

        assert_eq!(vfs.read(&main).expect("read file"), b"fn main() {}\n");

        let metadata = vfs.metadata(&main).expect("file metadata");
        assert_eq!(metadata.kind, FileKind::File);
        assert_eq!(metadata.len, 13);
        assert!(metadata.modified.is_some());

        let metadata = vfs.metadata(&src).expect("dir metadata");
        assert_eq!(metadata.kind, FileKind::Directory);

        cleanup(raw_root);
    }

    #[test]
    fn read_dir_reports_direct_children_and_kinds() {
        let (vfs, root, raw_root) = fixture("read-dir");
        let src = root.join("src").expect("join src");
        let readme = root.join("README.md").expect("join readme");

        vfs.create_dir_all(&src).expect("create src");
        vfs.write(&readme, b"# readme").expect("write readme");

        let mut entries = vfs.read_dir(&root).expect("read root");
        entries.sort_by(|a, b| a.name.cmp(&b.name));

        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name, "README.md");
        assert_eq!(entries[0].kind, FileKind::File);
        assert_eq!(entries[1].name, "src");
        assert_eq!(entries[1].kind, FileKind::Directory);

        cleanup(raw_root);
    }

    #[test]
    fn missing_files_are_not_found() {
        let (vfs, root, raw_root) = fixture("missing");
        let missing = root.join("missing.txt").expect("join missing");

        let error = vfs.read(&missing).expect_err("missing file");
        assert_eq!(error.kind(), io::ErrorKind::NotFound);

        cleanup(raw_root);
    }
}
