//! Bundled language set.
//!
//! These are registered through the same API a plugin would use. Rust is the
//! first built-in, matching FerroIDE's own language.

use crate::{LanguageDescriptor, LspCommand};

/// Every bundled language.
pub fn all() -> Vec<LanguageDescriptor> {
    vec![rust(), toml(), json(), yaml(), markdown(), xml()]
}

pub fn rust() -> LanguageDescriptor {
    LanguageDescriptor::new("Rust")
        .with_extensions(["rs"])
        .with_line_comment("//")
        .with_grammar("rust")
        .with_lsp(LspCommand::new("rust-analyzer"))
}

pub fn toml() -> LanguageDescriptor {
    LanguageDescriptor::new("TOML")
        .with_extensions(["toml"])
        .with_line_comment("#")
        .with_grammar("toml")
}

pub fn json() -> LanguageDescriptor {
    LanguageDescriptor::new("JSON")
        .with_extensions(["json"])
        .with_filenames([".jsonc"])
        .with_grammar("json")
}

pub fn yaml() -> LanguageDescriptor {
    LanguageDescriptor::new("YAML")
        .with_extensions(["yml", "yaml"])
        .with_line_comment("#")
        .with_grammar("yaml")
}

pub fn markdown() -> LanguageDescriptor {
    LanguageDescriptor::new("Markdown")
        .with_extensions(["md", "markdown"])
        .with_grammar("markdown")
}

pub fn xml() -> LanguageDescriptor {
    LanguageDescriptor::new("XML")
        .with_extensions(["xml", "xsd", "xhtml", "wsdl"])
        .with_grammar("xml")
}
