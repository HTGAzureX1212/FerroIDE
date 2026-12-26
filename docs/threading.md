# GPUI Threading Rules

FerroIDE follows GPUI's single-UI-thread model. UI state and rendering are not
thread-safe and must stay on the main thread.

## Thread map

| Context | Thread | UI access |
| --- | --- | --- |
| Render, actions, event handlers | UI/main | Yes |
| `cx.spawn(...)` | UI/main (foreground executor) | Yes, through `AsyncApp` |
| `foreground_executor()` | UI/main | Yes |
| `background_spawn(...)` | Background pool | No |
| `background_executor()` | Background pool | No |

`App`, `Window`, `Entity<T>`, `WeakEntity<T>`, and GPUI globals are
single-threaded. Do not move them into background futures.

## Rules

1. Never perform blocking filesystem work in a render or action handler.
2. Use `cx.spawn` for UI-thread async coordination.
3. Use `cx.background_spawn` or `background_executor().spawn` for file IO,
   directory scans, git, parsing, language servers, and terminal processes.
4. Background tasks may capture only `Send + 'static` data: paths, bytes,
   strings, and plain snapshots. They must not capture entities, windows, or
   GPUI globals.
5. Return the result to the UI thread before mutating state.
6. Do not share UI state through `Arc<Mutex<...>>`. Keep the UI model
   single-threaded and send messages/snapshots across the boundary.
7. File watcher callbacks run on other threads. Forward them through a channel
   and process them on the UI thread.
8. `Workspace` is UI-thread-only while it is a GPUI global. If it becomes
   shared with workers, split it into a UI model and a `Send` snapshot/event
   layer.

## Preferred shape

```text
UI thread                          Background pool
─────────────────────────────────────────────────────
Workspace state          ──spawn──▶  read_dir / read_file / watch
render/actions                      │
     ▲                              │
     └────── event/result ──────────┘
```

```rust
let task = cx.background_spawn(async move {
    // Send-only inputs and output.
    load_project_snapshot(root).await
});

cx.spawn(async move |cx| {
    let snapshot = task.await;

    cx.update(|cx| {
        cx.global_mut::<Workspace>().apply_snapshot(snapshot);
        cx.refresh_windows();
    });
})
.detach();
```

Use an event type for ongoing streams:

```rust
enum WorkspaceEvent {
    ProjectLoaded(ProjectSnapshot),
    FileLoaded { path: PathBuf, text: String },
    FileChanged(PathBuf),
    Error { message: String },
}
```

## Current shell boundary

`Workspace` is UI-thread-only. It owns layout state, the shared
`Arc<dyn Vfs>`, the current project snapshot, and the editor tabs:

- sidebar and bottom-panel visibility
- active bottom tab
- `Arc<dyn Vfs>`
- `Option<Project>`
- project loading/error state
- `EditorState` (open documents, tabs, active tab)

`File > Open Folder…` (or `Cmd+O`) shows the native folder picker. The
selected folder is normalized to a `VfsPath`, then scanned on the background
executor:

```rust
let scan = cx.background_spawn(async move {
    Project::scan(vfs.as_ref(), root)
});

let result = scan.await;

cx.update(|cx| match result {
    Ok(project) => complete_project_open(cx, project),
    Err(error) => fail_project_open(cx, error),
});
```

Opening a file from the tree follows the same shape. The path is marked
pending, `Document::load` runs on a worker through the VFS, and the finished
`Document` is inserted into `EditorState` on the UI thread:

```rust
let load = cx.background_spawn(async move {
    Document::load(vfs.as_ref(), path)
});

let result = load.await;

cx.update(|cx| match result {
    Ok(document) => {
        cx.global_mut::<Workspace>().editor.open(document);
    }
    Err(error) => { /* surface the error */ }
});
```

Saving (`Cmd+S`) snapshots the active document's text and revision on the UI
thread, writes on a worker, and then calls `mark_saved(revision, ...)`. Edits
made while the write is in flight keep the document dirty.

Tree expansion, tab activation, and selection are cheap UI-only mutations. Do
not pass `Project`, `EditorState`, documents, entities, or windows into a
background task; move owned path/text snapshots across the boundary instead.

