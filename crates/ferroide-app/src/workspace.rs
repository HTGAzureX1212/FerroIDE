//! UI-thread workspace state for the main window shell.
//!
//! This state is intentionally GPUI-global and single-threaded. Background
//! work must return Send snapshots/events to the UI thread before mutating it.

use std::sync::Arc;

use ferroide_project::Project;
use ferroide_vfs::{LocalVfs, Vfs, VfsPath};
use gpui_kit::{App, AppContext, Global, PathPromptOptions};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BottomTab {
    #[default]
    Problems,
    Terminal,
    Output,
}

impl BottomTab {
    pub const fn index(self) -> usize {
        match self {
            Self::Problems => 0,
            Self::Terminal => 1,
            Self::Output => 2,
        }
    }

    pub const fn from_index(index: usize) -> Self {
        match index {
            1 => Self::Terminal,
            2 => Self::Output,
            _ => Self::Problems,
        }
    }
}

pub struct Workspace {
    /// The VFS shared by project scanning and, later, the editor.
    pub vfs: Arc<dyn Vfs>,
    pub project: Option<Project>,
    pub project_loading: bool,
    pub project_error: Option<String>,
    pub sidebar_visible: bool,
    pub bottom_visible: bool,
    pub bottom_tab: BottomTab,
}

impl Global for Workspace {}

pub fn init(cx: &mut App) {
    cx.set_global(Workspace {
        vfs: Arc::new(LocalVfs::new()),
        project: None,
        project_loading: false,
        project_error: None,
        sidebar_visible: true,
        bottom_visible: false,
        bottom_tab: BottomTab::Problems,
    });
}

/// Show the native folder picker, then scan the selected folder on the
/// background executor.
pub fn open_folder(cx: &mut App) {
    let receiver = cx.prompt_for_paths(PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: Some("Open Folder".into()),
    });

    cx.spawn(async move |cx| {
        let paths = match receiver.await {
            Ok(Ok(Some(paths))) => paths,
            Ok(Ok(None)) => return,
            Ok(Err(error)) => {
                cx.update(|cx| fail_project_open(cx, error.to_string()));
                return;
            }
            Err(_) => return,
        };

        let Some(path) = paths.into_iter().next() else {
            return;
        };
        let root = match VfsPath::new(path) {
            Ok(root) => root,
            Err(error) => {
                cx.update(|cx| fail_project_open(cx, error.to_string()));
                return;
            }
        };

        cx.update(begin_project_open);
        let vfs = cx.update(|cx| cx.global::<Workspace>().vfs.clone());
        let scan = cx.background_spawn(async move { Project::scan(vfs.as_ref(), root) });
        let result = scan.await;

        cx.update(|cx| match result {
            Ok(project) => complete_project_open(cx, project),
            Err(error) => fail_project_open(cx, error.to_string()),
        });
    })
    .detach();
}

fn begin_project_open(cx: &mut App) {
    let workspace = cx.global_mut::<Workspace>();
    workspace.project = None;
    workspace.project_loading = true;
    workspace.project_error = None;
    cx.refresh_windows();
}

fn complete_project_open(cx: &mut App, project: Project) {
    let workspace = cx.global_mut::<Workspace>();
    workspace.project = Some(project);
    workspace.project_loading = false;
    workspace.project_error = None;
    workspace.sidebar_visible = true;
    cx.refresh_windows();
}

fn fail_project_open(cx: &mut App, error: impl Into<String>) {
    let workspace = cx.global_mut::<Workspace>();
    workspace.project = None;
    workspace.project_loading = false;
    workspace.project_error = Some(error.into());
    cx.refresh_windows();
}

pub fn toggle_project_dir(cx: &mut App, path: &VfsPath) {
    let changed = cx
        .global_mut::<Workspace>()
        .project
        .as_mut()
        .is_some_and(|project| project.toggle_expanded(path));
    if changed {
        cx.refresh_windows();
    }
}

pub fn select_project_file(cx: &mut App, path: &VfsPath) {
    let changed = cx
        .global_mut::<Workspace>()
        .project
        .as_mut()
        .is_some_and(|project| project.select(path));
    if changed {
        cx.refresh_windows();
    }
}

pub fn toggle_sidebar(cx: &mut App) {
    cx.global_mut::<Workspace>().sidebar_visible ^= true;
    cx.refresh_windows();
}

pub fn toggle_bottom_panel(cx: &mut App) {
    cx.global_mut::<Workspace>().bottom_visible ^= true;
    cx.refresh_windows();
}

pub fn select_bottom_tab(cx: &mut App, tab: BottomTab) {
    cx.global_mut::<Workspace>().bottom_tab = tab;
    cx.refresh_windows();
}
