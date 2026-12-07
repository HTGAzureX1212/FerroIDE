//! UI-thread workspace state for the main window shell.
//!
//! This state is intentionally GPUI-global and single-threaded. Background
//! work must return Send snapshots/events to the UI thread before mutating it.

use gpui_kit::{App, Global};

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

#[derive(Debug, Default)]
pub struct Workspace {
    pub sidebar_visible: bool,
    pub bottom_visible: bool,
    pub bottom_tab: BottomTab,
}

impl Global for Workspace {}

pub fn init(cx: &mut App) {
    cx.set_global(Workspace {
        sidebar_visible: true,
        bottom_visible: false,
        ..Default::default()
    });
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
