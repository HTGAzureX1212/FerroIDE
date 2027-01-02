//! UI-thread workspace state for the main window shell.
//!
//! This state is intentionally GPUI-global and single-threaded. Background
//! work must return Send snapshots/events to the UI thread before mutating it.
//!
//! The state itself lives here; operations are split by concern:
//!
//! - [`project`]: opening, scanning, and navigating the project tree.
//! - [`editor`]: opening files, tabs, cursor/selection from the mouse.
//! - [`save`]: saving documents and the unsaved-changes confirmation flow.
//! - [`lsp`]: language server sessions and diagnostics.

pub mod editor;
pub mod find;
pub mod lsp;
pub mod project;
pub mod save;

use std::{cell::Cell, sync::Arc, time::Duration};

pub use editor::*;
use ferroide_editor::{DocumentId, EditorState, Offset};
use ferroide_language::LanguageRegistry;
use ferroide_project::Project;
use ferroide_vfs::{LocalVfs, Vfs};
pub use find::*;
use gpui_kit::{AnyWindowHandle, App, FocusHandle, Global, ScrollHandle};
pub use lsp::*;
pub use project::*;
pub use save::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BottomTab {
    #[default]
    Problems,
    Terminal,
}

impl BottomTab {
    pub const fn title(self) -> &'static str {
        match self {
            Self::Problems => "Problems",
            Self::Terminal => "Terminal",
        }
    }
}

/// Section shown in the settings window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SettingsSection {
    #[default]
    Appearance,
    Editor,
    Behavior,
    Plugins,
}

impl SettingsSection {
    pub const fn title(self) -> &'static str {
        match self {
            Self::Appearance => "Appearance",
            Self::Editor => "Editor",
            Self::Behavior => "Behavior",
            Self::Plugins => "Plugins",
        }
    }
}

/// Editor text metrics, derived from settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EditorMetrics {
    pub font_size: f32,
    pub line_height: f32,
    pub tab_size: usize,
}

impl Default for EditorMetrics {
    fn default() -> Self {
        Self {
            font_size: 13.0,
            line_height: 20.0,
            tab_size: 4,
        }
    }
}

/// A tool window hosted in the sidebar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolWindow {
    #[default]
    Project,
    Search,
    Run,
}

impl ToolWindow {
    pub const fn title(self) -> &'static str {
        match self {
            Self::Project => "Project",
            Self::Search => "Search",
            Self::Run => "Run",
        }
    }
}

/// A close request waiting on the unsaved-changes confirmation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PendingClose {
    Tab(DocumentId),
    Window,
}

pub struct Workspace {
    /// The VFS shared by project scanning and the editor.
    pub vfs: Arc<dyn Vfs>,
    pub project: Option<Project>,
    pub project_loading: bool,
    pub project_error: Option<String>,
    pub editor: EditorState,
    /// Languages known to this workspace. Plugins will register here.
    pub languages: LanguageRegistry,
    /// Tree-sitter state for the editor view.
    pub highlighter: crate::shell::editor::highlight::HighlighterCache,
    /// Focus target for the editor text view.
    pub editor_focus: FocusHandle,
    pub editor_error: Option<String>,
    /// Scroll position of the editor text view, kept across frames.
    pub editor_scroll: ScrollHandle,
    /// Set by keyboard editing so the view reveals the caret once.
    pub scroll_to_caret: Cell<bool>,
    /// Current phase of the blinking caret.
    pub caret_visible: Cell<bool>,
    pub sidebar_visible: bool,
    pub active_tool: ToolWindow,
    pub bottom_visible: bool,
    pub bottom_tab: BottomTab,
    /// Anchor of an in-progress mouse selection.
    pub mouse_anchor: Option<Offset>,
    /// Tab under the pointer, for hover-only controls.
    pub hovered_tab: Option<DocumentId>,
    pub pending_close: Option<PendingClose>,
    pub close_guard_installed: bool,
    /// Whether the project dropdown in the title bar is open.
    pub project_menu_open: bool,
    /// Recently opened project roots, most recent first.
    pub recent_projects: Vec<std::path::PathBuf>,
    /// Find/replace bar state.
    pub find: FindState,
    /// Editor text metrics, kept in sync with settings.
    pub editor_metrics: EditorMetrics,
    /// Directory whose children the breadcrumb dropdown shows.
    pub breadcrumb_menu: Option<ferroide_vfs::VfsPath>,
    /// Scroll position of the project tree.
    pub project_scroll: ScrollHandle,
    /// Scroll position of the editor tab strip.
    pub tab_scroll: ScrollHandle,
    /// The small welcome window, until a project is opened.
    pub welcome_window: Option<AnyWindowHandle>,
    /// The main shell window, once opened.
    pub main_window: Option<AnyWindowHandle>,
    /// Last saved session, restored at startup.
    pub session: crate::session::Session,
    /// A startup restore is in progress; tabs should reopen after the scan.
    pub restoring_session: bool,
    /// Running language servers.
    pub lsp: Vec<LspSession>,
    /// Language server startup state, for the status bar.
    pub lsp_status: LspStatus,
    /// Diagnostics published by language servers.
    pub diagnostics: Diagnostics,
    /// A diagnostic to reveal once its file finishes loading.
    pub pending_jump: Option<(ferroide_vfs::VfsPath, ferroide_editor::Position)>,
    /// Settings window, when open.
    pub settings_window: Option<AnyWindowHandle>,
    /// Section shown in the settings window.
    pub settings_section: SettingsSection,
}

impl Global for Workspace {}

pub fn init(cx: &mut App) {
    let editor_focus = cx.focus_handle();
    cx.set_global(Workspace {
        vfs: Arc::new(LocalVfs::new()),
        project: None,
        project_loading: false,
        project_error: None,
        editor: EditorState::default(),
        languages: LanguageRegistry::with_builtins(),
        highlighter: crate::shell::editor::highlight::cache(),
        editor_focus,
        editor_error: None,
        editor_scroll: ScrollHandle::new(),
        scroll_to_caret: Cell::new(false),
        caret_visible: Cell::new(true),
        sidebar_visible: true,
        active_tool: ToolWindow::Project,
        bottom_visible: false,
        bottom_tab: BottomTab::Problems,
        mouse_anchor: None,
        hovered_tab: None,
        pending_close: None,
        close_guard_installed: false,
        project_menu_open: false,
        recent_projects: Vec::new(),
        find: FindState::default(),
        editor_metrics: EditorMetrics::default(),
        breadcrumb_menu: None,
        project_scroll: ScrollHandle::new(),
        tab_scroll: ScrollHandle::new(),
        welcome_window: None,
        main_window: None,
        session: crate::session::Session::load(cx),
        restoring_session: false,
        lsp: Vec::new(),
        lsp_status: LspStatus::default(),
        diagnostics: Diagnostics::default(),
        pending_jump: None,
        settings_window: None,
        settings_section: SettingsSection::default(),
    });
    cx.global_mut::<Workspace>().recent_projects = load_recent_projects(cx);

    start_caret_blink(cx);
}

/// Toggle the caret visibility on a timer while a document is open.
fn start_caret_blink(cx: &mut App) {
    const BLINK_INTERVAL: Duration = Duration::from_millis(530);

    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(BLINK_INTERVAL).await;

            let toggled = cx.update(|cx| {
                let workspace = cx.global::<Workspace>();
                if workspace.editor.active_document().is_none() {
                    workspace.caret_visible.set(true);
                    return false;
                }
                workspace.caret_visible.set(!workspace.caret_visible.get());
                true
            });

            if toggled {
                cx.update(|cx| cx.refresh_windows());
            }
        }
    })
    .detach();
}

/// Switch the settings window to a section.
pub fn show_settings_section(cx: &mut App, section: SettingsSection) {
    cx.global_mut::<Workspace>().settings_section = section;
    cx.refresh_windows();
}

/// Copy editor metrics from settings into the workspace.
pub fn apply_editor_settings(cx: &mut App, settings: &crate::settings::Settings) {
    let metrics = EditorMetrics {
        font_size: settings.font_size.clamp(8.0, 32.0),
        line_height: settings.line_height.clamp(10.0, 64.0),
        tab_size: settings.tab_size,
    };
    cx.global_mut::<Workspace>().editor_metrics = metrics;
}

pub fn toggle_sidebar(cx: &mut App) {
    cx.global_mut::<Workspace>().sidebar_visible ^= true;
    cx.refresh_windows();
}

/// Show a sidebar tool window, or hide the sidebar when it is already active.
pub fn select_tool(cx: &mut App, tool: ToolWindow) {
    let workspace = cx.global_mut::<Workspace>();
    if workspace.sidebar_visible && workspace.active_tool == tool {
        workspace.sidebar_visible = false;
    } else {
        workspace.active_tool = tool;
        workspace.sidebar_visible = true;
    }
    cx.refresh_windows();
}

/// Show a bottom panel tab, or hide the panel when it is already active.
pub fn select_bottom_tool(cx: &mut App, tab: BottomTab) {
    let workspace = cx.global_mut::<Workspace>();
    if workspace.bottom_visible && workspace.bottom_tab == tab {
        workspace.bottom_visible = false;
    } else {
        workspace.bottom_tab = tab;
        workspace.bottom_visible = true;
    }
    cx.refresh_windows();
}

pub fn toggle_bottom_panel(cx: &mut App) {
    cx.global_mut::<Workspace>().bottom_visible ^= true;
    cx.refresh_windows();
}
