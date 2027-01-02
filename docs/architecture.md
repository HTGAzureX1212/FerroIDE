# Architecture

FerroIDE is a Rust/GPUI desktop IDE. Crates are split by responsibility, and
the boundary between the UI thread and background work is documented in
[threading.md](threading.md).

## Crates

```text
ferroide            binary entry point
ferroide-app        application wiring: menus, actions, shell layout, workspace state
ferroide-ui         reusable UI components (typography, window chrome, widgets)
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
  lib.rs            startup, menus, actions, window creation
  about.rs          the About window
  actions.rs        application actions
  fonts.rs          bundled font registration
  theme.rs          default theme installation
  paths.rs          process-wide AppPaths global
  shell/
    mod.rs           MainWindow layout, shared shell helpers
    title_bar.rs     title bar, project switcher, settings
    project_menu.rs  project dropdown
    activity_bar.rs  left/right activity bars
    tool_window.rs   sidebar tool window dispatch
    project_panel.rs project tool window and file tree
    breadcrumb_menu.rs breadcrumb dropdown
    status_bar.rs    status bar and breadcrumbs
    bottom_panel.rs  bottom dock
    welcome.rs       welcome screen and its window
    editor/
      mod.rs         editor pane
      tabs.rs        tab strip
      find_bar.rs    find/replace bar
      highlight.rs   tree-sitter highlight state
      text_view/     virtualized text rendering
        mod.rs       view, virtualization, gutter
        frame.rs     per-frame metrics
        row.rs       one rendered line
        selection.rs selection bands
        shaping.rs   shaping, measuring, hit testing
      keys.rs        keyboard editing
      confirm.rs     unsaved-changes dialog
  workspace/
    mod.rs           Workspace global, layout state
    project.rs       opening, scanning, breadcrumbs
    lsp.rs           language server sessions and diagnostics
    find.rs          find/replace state
    editor.rs        opening files, tabs, undo/redo, mouse
    save.rs          saving and close confirmation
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
