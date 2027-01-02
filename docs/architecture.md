# Architecture

FerroIDE is a Rust/GPUI desktop IDE. Crates are split by responsibility, and
the boundary between the UI thread and background work is documented in
[threading.md](threading.md).

## Crates

```text
ferroide            binary entry point
ferroide-app        application wiring: menus, actions, shell layout, workspace state
ferroide-ui         reusable UI components (typography, window chrome, icon button, centered state)
ferroide-assets     bundled fonts, themes, icons, file-type mapping, asset source
ferroide-editor     editor model: buffers, documents, selections, history, tabs
ferroide-language   language registry: descriptors, file matching, built-ins
ferroide-lsp        LSP client: JSON-RPC framing, process transport, diagnostics
ferroide-project    project tree snapshot, scanning, expansion and selection
ferroide-vfs        virtual filesystem: VfsPath, LocalVfs, MemoryVfs
ferroide-paths      platform config/data/cache/log/state directories
ferroide-build-info version and build number constants
```

Dependency direction is one-way: `app` depends on the model and asset crates,
and the model crates (`editor`, `project`, `vfs`) never depend on GPUI.

## Inside `ferroide-app`

```text
src/
  lib.rs              startup: state init, menus, restore or welcome
  menus.rs            native menu bar, key bindings, action handlers
  actions.rs          application actions
  fonts.rs            bundled font registration
  theme.rs            theme loading and switching
  paths.rs            process-wide AppPaths global
  settings.rs         Settings model, persistence, SettingsSection
  session.rs          last-session capture and restore
  shell/
    mod.rs            MainWindow layout, shared shell helpers
    title_bar.rs     title bar, project switcher, settings
    project_menu.rs  project dropdown
    activity_bar.rs  left/right activity bars
    tool_window.rs   sidebar tool window dispatch
    project_panel.rs project tool window and file tree
    breadcrumbs.rs   clickable breadcrumb trail
    breadcrumb_menu.rs breadcrumb dropdown
    status_bar.rs    status bar, problem counts, LSP indicator
    bottom_panel.rs  bottom dock (toolbar + Problems/Terminal content)
    editor/
      mod.rs          editor pane
      tabs.rs         tab strip
      find_bar.rs    find/replace bar
      highlight.rs    tree-sitter highlight state
      text_view/     virtualized text rendering
        mod.rs        view, virtualization
        frame.rs      per-frame metrics
        gutter.rs     fixed line-number column
        runs.rs       highlight and find-match runs
        row.rs        one rendered line
        selection.rs  connected selection bands
        shaping.rs    shaping, measuring, hit testing
      keys.rs         keyboard editing
      confirm.rs      unsaved-changes dialog
  windows/
    mod.rs            window openers (welcome, main, settings, about)
    welcome.rs        welcome window and screen
    settings.rs       settings window
    about.rs          About window
  workspace/
    mod.rs            Workspace global, layout and tool-window state
    project.rs       opening, scanning, breadcrumb menu
    editor.rs        opening files, tabs, undo/redo, mouse
    save.rs           saving and close confirmation
    find.rs           find/replace state
    lsp/
      mod.rs          server sessions, startup, message dispatch
      diagnostics.rs  diagnostics store and counts
      documents.rs    document sync and diagnostic navigation
```

## Inside the model crates

```text
ferroide-editor/
  document/           Document, with line_ending, motion, and tests
  state.rs            EditorState (tabs, preview/pinned, active document)
  search.rs           literal/regex/whole-word search shared by the app
  buffer.rs           TextBuffer
  line_index.rs      incremental line starts
  history.rs          undo/redo
  selection.rs        anchor/head selection
  position.rs         Offset and Position

ferroide-project/
  node.rs             ProjectNode, VisibleEntry
  scan.rs             ScanOptions, directory scanning over the VFS
  project.rs          Project snapshot, expansion, selection, files()

ferroide-lsp/
  message.rs          JSON-RPC types and Content-Length framing
  transport.rs        child process and stdio threads
  client.rs           LspClient requests and notifications
  diagnostics.rs      LSP diagnostic types

ferroide-assets/
  icons.rs            JbIcon (UI icons) and FileTypeIcon (72 platform defaults)
  file_type.rs       extension -> FileTypeIcon
  source.rs           AssetSource (FerroIDE assets + GPUI Kit assets)
  tests.rs            theme, icon parse/render, asset source tests
```

## Extension direction

Language support is intended to be plugin-shaped:

- Core owns the editor model, VFS, project model, and extension points
  (language registry, grammar registration, file-type mapping).
- Languages (grammar, LSP command, icons, snippets) register through those
  points. Rust is bundled but registered like any other language, through the
  same `LanguageDescriptor` API a plugin will use.

The JetBrains file-type icons bundled today are the platform defaults; more
specific icons are meant to arrive with language plugins.
