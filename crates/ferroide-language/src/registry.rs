//! Language registry and file matching.

use std::{collections::HashMap, path::Path};

use crate::{LanguageDescriptor, LanguageId};

/// The set of known languages.
///
/// Plain text is registered first and owns [`LanguageId::PLAIN_TEXT`]. File
/// matching is case-insensitive; file names are checked before extensions.
/// The first language to claim an extension or file name keeps it.
#[derive(Clone, Debug)]
pub struct LanguageRegistry {
    languages: Vec<LanguageDescriptor>,
    by_extension: HashMap<String, LanguageId>,
    by_filename: HashMap<String, LanguageId>,
}

impl Default for LanguageRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl LanguageRegistry {
    /// An empty registry that already knows about plain text.
    pub fn new() -> Self {
        let mut registry = Self {
            languages: Vec::new(),
            by_extension: HashMap::new(),
            by_filename: HashMap::new(),
        };
        // Keep PLAIN_TEXT at index 0.
        registry.register(LanguageDescriptor::plain_text());
        registry
    }

    /// A registry with FerroIDE's bundled language set.
    pub fn with_builtins() -> Self {
        let mut registry = Self::new();
        for descriptor in crate::builtin::all() {
            registry.register(descriptor);
        }
        registry
    }

    /// Register a language and return its id.
    pub fn register(&mut self, descriptor: LanguageDescriptor) -> LanguageId {
        let id = LanguageId::from_index(self.languages.len() as u16);

        for extension in &descriptor.extensions {
            self.by_extension.entry(normalize(extension)).or_insert(id);
        }
        for filename in &descriptor.filenames {
            self.by_filename.entry(normalize(filename)).or_insert(id);
        }

        self.languages.push(LanguageDescriptor { id, ..descriptor });
        id
    }

    /// Resolve a path to a language, falling back to plain text.
    pub fn language_for_path(&self, path: &Path) -> LanguageId {
        if let Some(name) = path.file_name().and_then(|name| name.to_str())
            && let Some(id) = self.by_filename.get(&normalize(name))
        {
            return *id;
        }

        if let Some(extension) = path.extension().and_then(|extension| extension.to_str())
            && let Some(id) = self.by_extension.get(&normalize(extension))
        {
            return *id;
        }

        LanguageId::PLAIN_TEXT
    }

    pub fn descriptor(&self, id: LanguageId) -> Option<&LanguageDescriptor> {
        self.languages.get(id.index() as usize)
    }

    /// Display name for a language, e.g. `Rust`.
    pub fn name(&self, id: LanguageId) -> &str {
        self.descriptor(id)
            .map(|descriptor| descriptor.name.as_str())
            .unwrap_or("Plain Text")
    }

    pub fn languages(&self) -> &[LanguageDescriptor] {
        &self.languages
    }
}

fn normalize(value: &str) -> String {
    value.to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LspCommand;

    fn path(value: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(value)
    }

    #[test]
    fn plain_text_is_the_default_and_index_zero() {
        let registry = LanguageRegistry::new();
        assert_eq!(
            registry.language_for_path(&path("mystery.xyz")),
            LanguageId::PLAIN_TEXT
        );
        assert_eq!(
            registry
                .descriptor(LanguageId::PLAIN_TEXT)
                .map(|d| d.name.as_str()),
            Some("Plain Text")
        );
    }

    #[test]
    fn file_names_win_over_extensions() {
        let mut registry = LanguageRegistry::new();
        registry.register(LanguageDescriptor::new("TOML").with_extensions(["toml"]));
        let dockerfile = registry.register(
            LanguageDescriptor::new("Docker")
                .with_filenames(["Dockerfile"])
                .with_extensions(["toml"]),
        );

        assert_eq!(registry.language_for_path(&path("Dockerfile")), dockerfile);
        assert_eq!(
            registry.name(registry.language_for_path(&path("Cargo.toml"))),
            "TOML"
        );
    }

    #[test]
    fn matching_is_case_insensitive() {
        let mut registry = LanguageRegistry::new();
        let rust = registry.register(
            LanguageDescriptor::new("Rust")
                .with_extensions(["rs"])
                .with_filenames(["RustFile"]),
        );

        assert_eq!(registry.language_for_path(&path("main.RS")), rust);
        assert_eq!(registry.language_for_path(&path("rustfile")), rust);
    }

    #[test]
    fn first_registration_keeps_an_extension() {
        let mut registry = LanguageRegistry::new();
        let first = registry.register(LanguageDescriptor::new("First").with_extensions(["x"]));
        let second = registry.register(LanguageDescriptor::new("Second").with_extensions(["x"]));

        assert_ne!(first, second);
        assert_eq!(registry.language_for_path(&path("a.x")), first);
    }

    #[test]
    fn descriptors_round_trip_including_lsp() {
        let mut registry = LanguageRegistry::new();
        let id = registry.register(
            LanguageDescriptor::new("Rust")
                .with_extensions(["rs"])
                .with_line_comment("//")
                .with_grammar("rust")
                .with_lsp(LspCommand::new("rust-analyzer").with_args(["--stdio"])),
        );

        let descriptor = registry.descriptor(id).expect("descriptor");
        assert_eq!(descriptor.name, "Rust");
        assert_eq!(descriptor.line_comment.as_deref(), Some("//"));
        assert_eq!(descriptor.grammar.as_deref(), Some("rust"));
        assert_eq!(
            descriptor.lsp.as_ref().map(|lsp| lsp.command.as_str()),
            Some("rust-analyzer")
        );
    }

    #[test]
    fn builtins_resolve_common_files() {
        let registry = LanguageRegistry::with_builtins();

        assert_eq!(
            registry.name(registry.language_for_path(&path("main.rs"))),
            "Rust"
        );
        assert_eq!(
            registry.name(registry.language_for_path(&path("Cargo.toml"))),
            "TOML"
        );
        assert_eq!(
            registry.name(registry.language_for_path(&path("ci.yml"))),
            "YAML"
        );
        assert_eq!(
            registry.name(registry.language_for_path(&path("README.md"))),
            "Markdown"
        );
        assert_eq!(
            registry.name(registry.language_for_path(&path("data.json"))),
            "JSON"
        );
        assert_eq!(
            registry.name(registry.language_for_path(&path("notes.txt"))),
            "Plain Text"
        );
    }
}
