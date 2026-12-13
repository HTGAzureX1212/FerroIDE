//! File-type icons shared by the project tree and editor tabs.

use std::ffi::OsStr;

use crate::shell::icons::JbIcon;

/// Pick an icon for a file.
pub fn file_icon(name: &str, extension: Option<&OsStr>) -> JbIcon {
    let extension = extension
        .and_then(|extension| extension.to_str())
        .unwrap_or("");

    if name.eq_ignore_ascii_case("cargo.toml") {
        JbIcon::Package
    } else if name.eq_ignore_ascii_case("cargo.lock") {
        JbIcon::Locked
    } else if name.eq_ignore_ascii_case(".gitignore") || name.eq_ignore_ascii_case("rustfmt.toml") {
        JbIcon::Settings
    } else if extension.eq_ignore_ascii_case("rs") {
        JbIcon::Rust
    } else if extension.eq_ignore_ascii_case("toml") {
        JbIcon::Toml
    } else if extension.eq_ignore_ascii_case("yml") || extension.eq_ignore_ascii_case("yaml") {
        JbIcon::Yaml
    } else if extension.eq_ignore_ascii_case("md") {
        JbIcon::Markdown
    } else if extension.eq_ignore_ascii_case("json") {
        JbIcon::Json
    } else if extension.eq_ignore_ascii_case("xml") {
        JbIcon::Xml
    } else {
        JbIcon::Text
    }
}
