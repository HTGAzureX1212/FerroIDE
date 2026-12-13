//! Language detection from file extensions.

use ferroide_vfs::VfsPath;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LanguageId {
    #[default]
    Plain,
    Rust,
    Toml,
    Json,
    Markdown,
    Yaml,
}

impl LanguageId {
    pub fn from_path(path: &VfsPath) -> Self {
        let extension = path
            .extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or("");

        if extension.eq_ignore_ascii_case("rs") {
            Self::Rust
        } else if extension.eq_ignore_ascii_case("toml") {
            Self::Toml
        } else if extension.eq_ignore_ascii_case("json") {
            Self::Json
        } else if extension.eq_ignore_ascii_case("md") || extension.eq_ignore_ascii_case("markdown")
        {
            Self::Markdown
        } else if extension.eq_ignore_ascii_case("yml") || extension.eq_ignore_ascii_case("yaml") {
            Self::Yaml
        } else {
            Self::Plain
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Plain => "Plain Text",
            Self::Rust => "Rust",
            Self::Toml => "TOML",
            Self::Json => "JSON",
            Self::Markdown => "Markdown",
            Self::Yaml => "YAML",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(value: &str) -> VfsPath {
        VfsPath::new(std::env::temp_dir().join(value)).expect("absolute path")
    }

    #[test]
    fn detects_languages_by_extension() {
        assert_eq!(LanguageId::from_path(&path("main.rs")), LanguageId::Rust);
        assert_eq!(LanguageId::from_path(&path("Cargo.toml")), LanguageId::Toml);
        assert_eq!(LanguageId::from_path(&path("ci.yml")), LanguageId::Yaml);
        assert_eq!(
            LanguageId::from_path(&path("README.md")),
            LanguageId::Markdown
        );
        assert_eq!(LanguageId::from_path(&path("data.json")), LanguageId::Json);
        assert_eq!(LanguageId::from_path(&path("LICENSE")), LanguageId::Plain);
        assert_eq!(LanguageId::Rust.label(), "Rust");
    }
}
