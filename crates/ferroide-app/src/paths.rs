//! Process-wide application directory state.
//!
//! Directories are resolved once at startup and stored as a GPUI global so
//! every window sees the same configuration, data, cache, log, and state paths.

use std::ops::Deref;

use ferroide_paths::AppPaths;
use gpui_kit::{App, Global};

/// GPUI global wrapper around [`AppPaths`].
struct Paths(AppPaths);

impl Global for Paths {}

impl Deref for Paths {
    type Target = AppPaths;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// Resolve and register the application directories for this process.
///
/// Discovers the platform-appropriate paths, creates the root directories, and
/// stores the result as a GPUI global.
pub fn init(cx: &mut App) {
    let paths = AppPaths::discover().expect("failed to resolve application directories");
    paths
        .ensure()
        .expect("failed to create application directories");

    cx.set_global(Paths(paths));
}

/// The resolved application directories for this process.
///
/// # Panics
///
/// Panics if [`init`] has not been called.
pub fn get(cx: &App) -> &AppPaths {
    &cx.global::<Paths>().0
}
