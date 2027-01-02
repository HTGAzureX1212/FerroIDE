//! Project opening, scanning, and tree navigation.

use std::path::PathBuf;

use ferroide_project::Project;
use ferroide_vfs::VfsPath;
use gpui_kit::{App, AppContext, PathPromptOptions};

use crate::{
    paths,
    workspace::{Workspace, lsp},
};

const MAX_RECENT_PROJECTS: usize = 20;

/// Show the native folder picker, then open the selected folder.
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
        cx.update(|cx| open_project_path(cx, path));
    })
    .detach();
}

/// Open a project root, scanning it on the background executor.
pub fn open_project_path(cx: &mut App, path: PathBuf) {
    let root = match VfsPath::new(&path) {
        Ok(root) => root,
        Err(error) => {
            fail_project_open(cx, error.to_string());
            return;
        }
    };

    begin_project_open(cx);
    let vfs = cx.global::<Workspace>().vfs.clone();
    let scan = cx.background_spawn(async move { Project::scan(vfs.as_ref(), root) });

    cx.spawn(async move |cx| {
        let result = scan.await;
        cx.update(|cx| match result {
            Ok(project) => complete_project_open(cx, project),
            Err(error) => fail_project_open(cx, error.to_string()),
        });
    })
    .detach();
}

/// Toggle the project dropdown in the title bar.
pub fn toggle_project_menu(cx: &mut App) {
    let workspace = cx.global_mut::<Workspace>();
    workspace.project_menu_open ^= true;
    if workspace.project_menu_open {
        workspace.breadcrumb_menu = None;
    }
    cx.refresh_windows();
}

pub fn close_project_menu(cx: &mut App) {
    if cx.global_mut::<Workspace>().project_menu_open {
        cx.global_mut::<Workspace>().project_menu_open = false;
        cx.refresh_windows();
    }
}

/// Read the recent project list. Missing or unreadable files mean none.
pub fn load_recent_projects(cx: &App) -> Vec<PathBuf> {
    let file = paths::get(cx).recent_projects_file();
    let Ok(contents) = std::fs::read_to_string(file) else {
        return Vec::new();
    };

    contents
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(PathBuf::from)
        .take(MAX_RECENT_PROJECTS)
        .collect()
}

fn remember_recent_project(cx: &mut App, root: &std::path::Path) {
    let workspace = cx.global_mut::<Workspace>();
    workspace.recent_projects.retain(|recent| recent != root);
    workspace.recent_projects.insert(0, root.to_path_buf());
    workspace.recent_projects.truncate(MAX_RECENT_PROJECTS);

    let contents = workspace
        .recent_projects
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>()
        .join("\n");
    let file = paths::get(cx).recent_projects_file();
    if let Some(parent) = file.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(file, contents);
}

fn begin_project_open(cx: &mut App) {
    let workspace = cx.global_mut::<Workspace>();
    workspace.project = None;
    workspace.project_loading = true;
    workspace.project_error = None;
    workspace.project_menu_open = false;
    cx.refresh_windows();
}

fn complete_project_open(cx: &mut App, project: Project) {
    let workspace = cx.global_mut::<Workspace>();
    workspace.project = Some(project);
    workspace.project_loading = false;
    workspace.project_error = None;
    workspace.editor.close_all();
    workspace.editor_error = None;
    workspace.sidebar_visible = true;
    workspace.project_menu_open = false;
    workspace
        .project_scroll
        .set_offset(gpui_kit::Point::default());
    let root = workspace
        .project
        .as_ref()
        .map(|project| project.root().as_path().to_path_buf());
    cx.refresh_windows();

    if let Some(root) = root {
        remember_recent_project(cx, root.as_path());
    }

    // Leave the welcome window for the full shell.
    let welcome = cx.global_mut::<Workspace>().welcome_window.take();
    if cx.global::<Workspace>().main_window.is_none() {
        crate::windows::open_main_window(cx);
    }
    if let Some(handle) = welcome {
        cx.update_window(handle, |_, window, _| window.remove_window())
            .ok();
    }

    if cx.global::<Workspace>().restoring_session {
        cx.global_mut::<Workspace>().restoring_session = false;
        crate::session::restore_workspace(cx);
    }

    crate::session::save_workspace(cx);
    lsp::start_servers(cx);
}

fn fail_project_open(cx: &mut App, error: impl Into<String>) {
    let workspace = cx.global_mut::<Workspace>();
    workspace.project = None;
    workspace.project_loading = false;
    workspace.project_error = Some(error.into());
    cx.refresh_windows();

    // A failed startup restore must not leave the app windowless.
    if cx.global::<Workspace>().main_window.is_none()
        && cx.global::<Workspace>().welcome_window.is_none()
    {
        crate::windows::open_welcome_window(cx);
    }
}

pub fn collapse_project(cx: &mut App) {
    if let Some(project) = cx.global_mut::<Workspace>().project.as_mut() {
        project.collapse_all();
        cx.refresh_windows();
    }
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

/// Open the breadcrumb dropdown for a directory.
pub fn open_breadcrumb_menu(cx: &mut App, path: VfsPath) {
    let workspace = cx.global_mut::<Workspace>();
    workspace.project_menu_open = false;
    workspace.breadcrumb_menu = Some(path);
    cx.refresh_windows();
}

pub fn close_breadcrumb_menu(cx: &mut App) {
    if cx
        .global_mut::<Workspace>()
        .breadcrumb_menu
        .take()
        .is_some()
    {
        cx.refresh_windows();
    }
}

/// Act on a breadcrumb dropdown entry.
///
/// Directories drill into themselves; files open in the editor.
pub fn breadcrumb_select(cx: &mut App, path: VfsPath, is_dir: bool) {
    if is_dir {
        if let Some(project) = cx.global_mut::<Workspace>().project.as_mut() {
            project.expand(&path);
        }
        cx.global_mut::<Workspace>().breadcrumb_menu = Some(path);
        cx.refresh_windows();
    } else {
        cx.global_mut::<Workspace>().breadcrumb_menu = None;
        crate::workspace::editor::open_project_file(cx, &path);
    }
}
