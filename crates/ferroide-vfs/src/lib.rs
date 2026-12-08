//! Virtual file system abstraction for FerroIDE.
//!
//! The VFS is deliberately small: it exposes the blocking operations the
//! project scanner and editor need, with no GPUI dependency. Callers are
//! expected to run these operations on a background executor and move plain
//! data back to the UI thread.
//!
//! Two implementations are provided:
//!
//! - [`LocalVfs`] reads and writes the real filesystem.
//! - [`MemoryVfs`] is an in-memory tree for tests and future overlays.

use std::{ffi::OsString, io, time::SystemTime};

mod local;
mod memory;
mod path;

pub use local::LocalVfs;
pub use memory::MemoryVfs;
pub use path::VfsPath;

/// The kind of an entry in the VFS.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FileKind {
    File,
    Directory,
    Symlink,
    Other,
}

impl FileKind {
    pub const fn is_file(self) -> bool {
        matches!(self, Self::File)
    }

    pub const fn is_dir(self) -> bool {
        matches!(self, Self::Directory)
    }

    pub const fn is_symlink(self) -> bool {
        matches!(self, Self::Symlink)
    }
}

/// Metadata returned by a VFS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Metadata {
    pub kind: FileKind,
    pub len: u64,
    pub modified: Option<SystemTime>,
}

/// One direct child returned by [`Vfs::read_dir`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirEntry {
    pub path: VfsPath,
    pub name: OsString,
    pub kind: FileKind,
}

/// Filesystem operations needed by FerroIDE.
///
/// All methods block. Run them on a background executor when they may touch
/// real disk.
pub trait Vfs: Send + Sync {
    fn read(&self, path: &VfsPath) -> io::Result<Vec<u8>>;

    fn write(&self, path: &VfsPath, bytes: &[u8]) -> io::Result<()>;

    /// Follows symlinks.
    fn metadata(&self, path: &VfsPath) -> io::Result<Metadata>;

    /// Returns direct children. Entry kinds are reported without following
    /// symlinks.
    fn read_dir(&self, path: &VfsPath) -> io::Result<Vec<DirEntry>>;

    fn create_dir_all(&self, path: &VfsPath) -> io::Result<()>;

    fn exists(&self, path: &VfsPath) -> bool {
        self.metadata(path).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    fn assert_send_sync<T: Send + Sync + ?Sized>() {}

    #[test]
    fn vfs_is_object_safe_and_send_sync() {
        assert_send_sync::<dyn Vfs>();

        let root = VfsPath::new(std::env::temp_dir()).expect("temp dir is absolute");
        let vfs: Arc<dyn Vfs> = Arc::new(MemoryVfs::new(root.clone()));
        vfs.create_dir_all(&root.join("src").expect("join src"))
            .expect("create dir");
        vfs.write(
            &root.join("src/lib.rs").expect("join file"),
            b"fn main() {}",
        )
        .expect("write file");

        assert!(vfs.exists(&root.join("src/lib.rs").expect("join file")));
    }
}
