//! Platform-aware locations for FerroIDE's configuration, data, caches, logs,
//! and state.
//!
//! The default layout follows platform conventions:
//!
//! - macOS: `~/Library/Application Support/FerroIDE`,
//!   `~/Library/Caches/FerroIDE`, and `~/Library/Logs/FerroIDE`
//! - Windows: `%APPDATA%\FerroIDE` and `%LOCALAPPDATA%\FerroIDE`
//! - Linux: the XDG config, data, cache, state, and runtime directories
//!
//! A self-contained layout is used when a `data` directory sits next to the
//! executable, or when `FERROIDE_HOME` is set. Individual categories can be
//! overridden with `FERROIDE_CONFIG_DIR`, `FERROIDE_DATA_DIR`,
//! `FERROIDE_CACHE_DIR`, `FERROIDE_LOG_DIR`, and `FERROIDE_STATE_DIR`.

use std::{
    io,
    path::{Path, PathBuf},
};

#[cfg(target_os = "linux")]
const APP_DIR: &str = "ferroide";
#[cfg(not(target_os = "linux"))]
const APP_DIR: &str = "FerroIDE";

/// Resolved directories for the running FerroIDE instance.
///
/// Use [`AppPaths::discover`] for the platform-aware layout, or
/// [`AppPaths::from_root`] for a self-contained layout such as a test or a
/// portable installation.
#[derive(Clone, Debug)]
pub struct AppPaths {
    install: PathBuf,
    config: PathBuf,
    data: PathBuf,
    cache: PathBuf,
    logs: PathBuf,
    state: PathBuf,
    runtime: Option<PathBuf>,
    portable: bool,
}

impl AppPaths {
    /// Resolve the directories for this process.
    ///
    /// Precedence:
    ///
    /// 1. `FERROIDE_HOME` as a base root.
    /// 2. A `data` directory next to the executable.
    /// 3. The platform's config, data, cache, state, and log directories.
    ///
    /// The individual `FERROIDE_*_DIR` variables override their category after
    /// the base layout is resolved.
    pub fn discover() -> io::Result<Self> {
        let install = install_dir();

        let mut paths = if let Some(root) = env_path("FERROIDE_HOME") {
            Self::from_root(root, install.clone())
        } else if let Some(root) = portable_root(&install) {
            Self::portable(root, install.clone())
        } else {
            Self::platform(install.clone())?
        };

        if let Some(dir) = env_path("FERROIDE_CONFIG_DIR") {
            paths.config = dir;
        }
        if let Some(dir) = env_path("FERROIDE_DATA_DIR") {
            paths.data = dir;
        }
        if let Some(dir) = env_path("FERROIDE_CACHE_DIR") {
            paths.cache = dir;
        }
        if let Some(dir) = env_path("FERROIDE_LOG_DIR") {
            paths.logs = dir;
        }
        if let Some(dir) = env_path("FERROIDE_STATE_DIR") {
            paths.state = dir;
        }

        Ok(paths)
    }

    fn platform(install: PathBuf) -> io::Result<Self> {
        let config = dirs::config_dir()
            .map(|dir| dir.join(APP_DIR))
            .ok_or_else(|| missing("config"))?;
        let data = dirs::data_dir()
            .map(|dir| dir.join(APP_DIR))
            .ok_or_else(|| missing("data"))?;
        let cache = dirs::cache_dir()
            .map(|dir| dir.join(APP_DIR))
            .ok_or_else(|| missing("cache"))?;
        let state = dirs::state_dir()
            .map(|dir| dir.join(APP_DIR))
            .unwrap_or_else(|| data.join("state"));
        let logs = platform_log_dir().unwrap_or_else(|| cache.join("logs"));
        let runtime = dirs::runtime_dir().map(|dir| dir.join(APP_DIR));

        Ok(Self {
            install,
            config,
            data,
            cache,
            logs,
            state,
            runtime,
            portable: false,
        })
    }

    /// Build a self-contained layout rooted at `root`.
    ///
    /// The returned layout uses `config/`, `data/`, `cache/`, `logs/`, `state/`,
    /// and `run/` subdirectories under `root`.
    pub fn from_root(root: impl Into<PathBuf>, install: impl Into<PathBuf>) -> Self {
        let root = root.into();

        Self {
            install: install.into(),
            config: root.join("config"),
            data: root.join("data"),
            cache: root.join("cache"),
            logs: root.join("logs"),
            state: root.join("state"),
            runtime: Some(root.join("run")),
            portable: false,
        }
    }

    /// Build a portable layout rooted at `root`, next to the executable.
    ///
    /// This is selected automatically when a `data` directory exists next to
    /// the executable.
    pub fn portable(root: impl Into<PathBuf>, install: impl Into<PathBuf>) -> Self {
        let mut paths = Self::from_root(root, install);
        paths.portable = true;
        paths
    }

    /// Create the root directories.
    pub fn ensure(&self) -> io::Result<()> {
        for dir in [
            self.config.as_path(),
            self.data.as_path(),
            self.cache.as_path(),
            self.logs.as_path(),
            self.state.as_path(),
        ] {
            std::fs::create_dir_all(dir)?;
        }

        if let Some(runtime) = &self.runtime {
            std::fs::create_dir_all(runtime)?;
        }

        Ok(())
    }

    /// The directory containing the executable, or its macOS `Resources`
    /// directory when running from an app bundle.
    pub fn install_dir(&self) -> &Path {
        &self.install
    }

    /// The directory for user-editable configuration.
    pub fn config_dir(&self) -> &Path {
        &self.config
    }

    /// The directory for app-managed data such as plugins and toolchains.
    pub fn data_dir(&self) -> &Path {
        &self.data
    }

    /// The directory for regenerable caches such as indexes and icon caches.
    pub fn cache_dir(&self) -> &Path {
        &self.cache
    }

    /// The directory for application logs.
    pub fn logs_dir(&self) -> &Path {
        &self.logs
    }

    /// The directory for persistent, non-user-editable state.
    pub fn state_dir(&self) -> &Path {
        &self.state
    }

    /// The transient runtime directory, used for sockets and locks.
    pub fn runtime_dir(&self) -> Option<&Path> {
        self.runtime.as_deref()
    }

    /// Whether this layout was selected as a portable installation.
    pub fn is_portable(&self) -> bool {
        self.portable
    }

    /// The path of the user settings file.
    pub fn settings_file(&self) -> PathBuf {
        self.config.join("settings.json")
    }

    /// The directory for user-installed themes.
    pub fn themes_dir(&self) -> PathBuf {
        self.config.join("themes")
    }

    /// The directory for user-installed fonts.
    pub fn fonts_dir(&self) -> PathBuf {
        self.config.join("fonts")
    }

    /// The directory for installed plugins.
    pub fn plugins_dir(&self) -> PathBuf {
        self.data.join("plugins")
    }

    /// The directory for caches that can be regenerated.
    pub fn indexes_dir(&self) -> PathBuf {
        self.cache.join("indexes")
    }

    /// The path of the recent-projects state file.
    pub fn recent_projects_file(&self) -> PathBuf {
        self.state.join("recent_projects.json")
    }

    /// The path of the last-session state file.
    pub fn session_file(&self) -> PathBuf {
        self.state.join("session.json")
    }

    /// Optional directory for assets shipped next to the executable.
    pub fn assets_dir(&self) -> PathBuf {
        self.install.join("assets")
    }
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn missing(what: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::NotFound,
        format!("could not resolve the {what} directory"),
    )
}

fn install_dir() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
    let dir = exe.parent().unwrap_or(Path::new(".")).to_path_buf();

    #[cfg(target_os = "macos")]
    {
        if dir.file_name().and_then(|name| name.to_str()) == Some("MacOS") {
            return dir
                .parent()
                .map(|parent| parent.join("Resources"))
                .unwrap_or(dir);
        }
    }

    dir
}

/// A `data` directory next to the executable selects a portable layout.
fn portable_root(install: &Path) -> Option<PathBuf> {
    let data = install.join("data");

    data.is_dir().then_some(data)
}

#[cfg(target_os = "macos")]
fn platform_log_dir() -> Option<PathBuf> {
    dirs::home_dir().map(|home| home.join("Library/Logs").join(APP_DIR))
}

#[cfg(target_os = "windows")]
fn platform_log_dir() -> Option<PathBuf> {
    dirs::data_local_dir().map(|dir| dir.join(APP_DIR).join("logs"))
}

#[cfg(all(unix, not(target_os = "macos")))]
fn platform_log_dir() -> Option<PathBuf> {
    dirs::state_dir()
        .or_else(dirs::data_local_dir)
        .map(|dir| dir.join(APP_DIR).join("logs"))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;

    static NEXT_TEMP_DIR: AtomicU64 = AtomicU64::new(0);

    fn temp_root() -> PathBuf {
        let id = NEXT_TEMP_DIR.fetch_add(1, Ordering::Relaxed);

        std::env::temp_dir().join(format!("ferroide-paths-{}-{id}", std::process::id()))
    }

    #[test]
    fn from_root_builds_a_self_contained_layout() {
        let root = temp_root();
        let install = root.join("install");
        let paths = AppPaths::from_root(root.clone(), install.clone());

        assert_eq!(paths.config_dir(), root.join("config"));
        assert_eq!(paths.data_dir(), root.join("data"));
        assert_eq!(paths.cache_dir(), root.join("cache"));
        assert_eq!(paths.logs_dir(), root.join("logs"));
        assert_eq!(paths.state_dir(), root.join("state"));
        assert_eq!(paths.assets_dir(), install.join("assets"));
        assert!(!paths.is_portable());

        paths.ensure().unwrap();
        assert!(paths.config_dir().is_dir());
        assert!(paths.logs_dir().is_dir());

        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn portable_layout_marks_the_instance_portable() {
        let root = temp_root();
        let paths = AppPaths::portable(root.clone(), root.clone());

        assert!(paths.is_portable());
        assert_eq!(paths.runtime_dir(), Some(root.join("run").as_path()));

        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn helper_paths_stay_under_their_roots() {
        let root = temp_root();
        let paths = AppPaths::from_root(root.clone(), root.clone());

        assert_eq!(paths.settings_file(), root.join("config/settings.json"));
        assert_eq!(paths.themes_dir(), root.join("config/themes"));
        assert_eq!(paths.fonts_dir(), root.join("config/fonts"));
        assert_eq!(paths.plugins_dir(), root.join("data/plugins"));
        assert_eq!(paths.indexes_dir(), root.join("cache/indexes"));
        assert_eq!(paths.session_file(), root.join("state/session.json"));
        assert_eq!(
            paths.recent_projects_file(),
            root.join("state/recent_projects.json")
        );

        std::fs::remove_dir_all(&root).ok();
    }
}
