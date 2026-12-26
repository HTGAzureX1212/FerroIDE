//! Persisted session state: the last project, open tabs, window, and layout.
//!
//! Stored as JSON in `AppPaths::state_dir()`. Restored on the next launch so
//! the IDE reopens where it left off.

use std::path::PathBuf;

use gpui_kit::{App, Window};
use serde::{Deserialize, Serialize};

use crate::{paths, workspace::Workspace};

/// Everything restored on the next launch.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    /// Last opened project root.
    pub project: Option<PathBuf>,
    /// Open editor tabs, in tab order.
    pub tabs: Vec<PathBuf>,
    /// The tab that was active.
    pub active_tab: Option<PathBuf>,
    /// Last main window position and size.
    pub window: Option<WindowState>,
    #[serde(default = "default_true")]
    pub sidebar_visible: bool,
    pub bottom_visible: bool,
}

fn default_true() -> bool {
    true
}

/// Window geometry, in logical pixels.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct WindowState {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Session {
    /// Read the saved session. Missing or corrupt files mean an empty one.
    pub fn load(cx: &App) -> Self {
        let file = paths::get(cx).session_file();
        let Ok(contents) = std::fs::read_to_string(file) else {
            return Self::default();
        };

        serde_json::from_str(&contents).unwrap_or_default()
    }

    /// Write the session to disk.
    pub fn save(&self, cx: &App) {
        let file = paths::get(cx).session_file();
        if let Some(parent) = file.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(file, json);
        }
    }

    /// Snapshot the live workspace, without window geometry.
    fn capture_workspace(cx: &App) -> Self {
        let workspace = cx.global::<Workspace>();
        let mut tabs = Vec::new();
        let mut active_tab = None;

        for tab in workspace.editor.tabs() {
            let Some(document) = workspace.editor.document(tab.id()) else {
                continue;
            };
            let Some(path) = document.path() else {
                continue;
            };
            let path = path.as_path().to_path_buf();
            if workspace.editor.active_id() == Some(tab.id()) {
                active_tab = Some(path.clone());
            }
            tabs.push(path);
        }

        Self {
            project: workspace
                .project
                .as_ref()
                .map(|project| project.root().as_path().to_path_buf()),
            tabs,
            active_tab,
            window: None,
            sidebar_visible: workspace.sidebar_visible,
            bottom_visible: workspace.bottom_visible,
        }
    }

    /// Snapshot the live workspace and window.
    pub fn capture(cx: &App, window: &Window) -> Self {
        let mut session = Self::capture_workspace(cx);
        let bounds = window.bounds();

        session.window = Some(WindowState {
            x: f32::from(bounds.origin.x),
            y: f32::from(bounds.origin.y),
            width: f32::from(bounds.size.width),
            height: f32::from(bounds.size.height),
        });
        session
    }
}

/// Capture the current session and write it out.
pub fn save(cx: &App, window: &Window) {
    let session = Session::capture(cx, window);
    session.save(cx);
}

/// Save the workspace state, keeping the last known window geometry.
///
/// Used after project and tab changes, so a quit that never closes a window
/// still persists them.
pub fn save_workspace(cx: &mut App) {
    let mut session = Session::capture_workspace(cx);
    session.window = cx.global::<Workspace>().session.window;
    session.save(cx);
    cx.global_mut::<Workspace>().session = session;
}

/// Reopen the saved project at startup.
///
/// Returns false when there is nothing to restore, so the caller can show the
/// welcome window instead.
pub fn restore(cx: &mut App) -> bool {
    let project = cx.global::<Workspace>().session.project.clone();
    let Some(project) = project.filter(|project| project.is_dir()) else {
        return false;
    };

    cx.global_mut::<Workspace>().restoring_session = true;
    crate::workspace::open_project_path(cx, project);
    true
}

/// Reapply the saved layout and reopen the saved tabs after the project scan.
pub fn restore_workspace(cx: &mut App) {
    let session = cx.global::<Workspace>().session.clone();

    {
        let workspace = cx.global_mut::<Workspace>();
        workspace.sidebar_visible = session.sidebar_visible;
        workspace.bottom_visible = session.bottom_visible;
    }

    let Some(project) = cx.global::<Workspace>().project.as_ref() else {
        return;
    };

    // Skip tabs that no longer exist in the project snapshot.
    let mut paths: Vec<ferroide_vfs::VfsPath> = session
        .tabs
        .iter()
        .filter_map(|path| ferroide_vfs::VfsPath::new(path).ok())
        .filter(|path| project.find(path).is_some())
        .collect();

    // Open the active tab last so it ends up focused.
    if let Some(active) = session
        .active_tab
        .as_ref()
        .and_then(|active| ferroide_vfs::VfsPath::new(active).ok())
    {
        paths.retain(|path| path != &active);
        paths.push(active);
    }

    for path in paths {
        crate::workspace::editor::open_project_file(cx, &path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_round_trips_through_json() {
        let session = Session {
            project: Some("/tmp/project".into()),
            tabs: vec!["/tmp/project/a.rs".into(), "/tmp/project/b.rs".into()],
            active_tab: Some("/tmp/project/b.rs".into()),
            window: Some(WindowState {
                x: 10.0,
                y: 20.0,
                width: 1440.0,
                height: 900.0,
            }),
            sidebar_visible: false,
            bottom_visible: true,
        };

        let json = serde_json::to_string(&session).expect("serialize");
        let restored: Session = serde_json::from_str(&json).expect("deserialize");

        assert_eq!(restored.project, session.project);
        assert_eq!(restored.tabs, session.tabs);
        assert_eq!(restored.active_tab, session.active_tab);
        assert_eq!(restored.window.map(|w| w.width), Some(1440.0));
        assert!(!restored.sidebar_visible);
        assert!(restored.bottom_visible);
    }

    #[test]
    fn partial_json_falls_back_to_defaults() {
        let session: Session = serde_json::from_str(r#"{"bottom_visible":true}"#).expect("parse");

        assert!(session.project.is_none());
        assert!(session.tabs.is_empty());
        assert!(
            session.sidebar_visible,
            "missing sidebar state defaults to visible"
        );
        assert!(session.bottom_visible);
    }
}
