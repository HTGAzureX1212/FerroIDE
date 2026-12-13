//! Project opening, scanning, and tree navigation.

use ferroide_project::Project;
use ferroide_vfs::VfsPath;
use gpui_kit::{App, AppContext, PathPromptOptions};

use crate::workspace::Workspace;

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
    workspace.editor.close_all();
    workspace.editor_error = None;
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
