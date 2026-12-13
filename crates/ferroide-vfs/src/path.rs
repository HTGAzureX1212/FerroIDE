//! Absolute, normalized paths for the VFS.

use std::{
    ffi::OsStr,
    fmt, io,
    path::{Component, Path, PathBuf},
    str::FromStr,
    sync::Arc,
};

/// An absolute, lexically normalized path.
///
/// `VfsPath` intentionally does not perform I/O. It removes `.` components and
/// resolves `..` lexically, never escaping the filesystem root.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VfsPath {
    path: Arc<Path>,
}

impl VfsPath {
    /// Create a VFS path from an absolute path.
    ///
    /// Relative paths are rejected with [`io::ErrorKind::InvalidInput`].
    pub fn new(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        if !path.is_absolute() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("VFS path must be absolute: {}", path.display()),
            ));
        }

        let normalized = normalize(path);
        if !normalized.is_absolute() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("VFS path could not be normalized: {}", path.display()),
            ));
        }

        Ok(Self {
            path: Arc::from(normalized.as_path()),
        })
    }

    pub fn as_path(&self) -> &Path {
        &self.path
    }

    /// Borrow the shared path allocation without copying.
    ///
    /// Useful for `ElementId::Path`, which needs an `Arc<Path>`.
    pub fn shared_path(&self) -> Arc<Path> {
        self.path.clone()
    }

    pub fn into_path_buf(self) -> PathBuf {
        self.path.to_path_buf()
    }

    /// Append a relative path and normalize the result.
    pub fn join(&self, path: impl AsRef<Path>) -> io::Result<Self> {
        Self::new(self.as_path().join(path.as_ref()))
    }

    pub fn parent(&self) -> Option<Self> {
        self.as_path()
            .parent()
            .and_then(|parent| Self::new(parent).ok())
    }

    pub fn file_name(&self) -> Option<&OsStr> {
        self.as_path().file_name()
    }

    pub fn extension(&self) -> Option<&OsStr> {
        self.as_path().extension()
    }

    pub fn display(&self) -> std::path::Display<'_> {
        self.as_path().display()
    }
}

impl AsRef<Path> for VfsPath {
    fn as_ref(&self) -> &Path {
        self.as_path()
    }
}

impl From<VfsPath> for PathBuf {
    fn from(path: VfsPath) -> Self {
        path.into_path_buf()
    }
}

impl fmt::Display for VfsPath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_path().display().fmt(formatter)
    }
}

impl FromStr for VfsPath {
    type Err = io::Error;

    fn from_str(path: &str) -> Result<Self, Self::Err> {
        Self::new(path)
    }
}

impl TryFrom<&Path> for VfsPath {
    type Error = io::Error;

    fn try_from(path: &Path) -> Result<Self, Self::Error> {
        Self::new(path)
    }
}

impl TryFrom<PathBuf> for VfsPath {
    type Error = io::Error;

    fn try_from(path: PathBuf) -> Result<Self, Self::Error> {
        Self::new(path)
    }
}

fn normalize(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();

    for component in path.components() {
        match component {
            Component::Prefix(prefix) => normalized.push(prefix.as_os_str()),
            Component::RootDir => normalized.push(Component::RootDir.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                // Popping at the root is a no-op, so `..` cannot escape it.
                normalized.pop();
            }
            Component::Normal(part) => normalized.push(part),
        }
    }

    normalized
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_relative_paths() {
        let error = VfsPath::new("relative/path").expect_err("relative path is rejected");
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn normalizes_current_and_parent_components() {
        let base = std::env::temp_dir();
        let path = base.join("a/./b/../c");
        let vfs_path = VfsPath::new(path).expect("absolute path");

        assert_eq!(vfs_path.as_path(), base.join("a/c"));
    }

    #[test]
    fn parent_and_file_name_are_absolute() {
        let base = std::env::temp_dir();
        let path = VfsPath::new(base.join("a/b.txt")).expect("absolute path");

        assert_eq!(path.file_name(), Some(OsStr::new("b.txt")));
        assert_eq!(path.extension(), Some(OsStr::new("txt")));

        let parent = path.parent().expect("parent");
        assert!(parent.as_path().is_absolute());
        assert_eq!(parent.as_path(), base.join("a"));
    }

    #[test]
    fn join_normalizes_the_result() {
        let base = VfsPath::new(std::env::temp_dir()).expect("absolute path");
        let joined = base.join("a/../b").expect("join");

        assert_eq!(joined.as_path(), std::env::temp_dir().join("b"));
    }
}
