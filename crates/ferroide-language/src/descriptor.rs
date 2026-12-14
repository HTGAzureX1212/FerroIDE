//! Language declarations.

use crate::LanguageId;

/// A command that starts a language server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LspCommand {
    pub command: String,
    pub args: Vec<String>,
}

impl LspCommand {
    pub fn new(command: impl Into<String>) -> Self {
        Self {
            command: command.into(),
            args: Vec::new(),
        }
    }

    pub fn with_args(mut self, args: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.args = args.into_iter().map(Into::into).collect();
        self
    }
}

/// Everything the IDE knows about one language.
///
/// Descriptors are registered in a [`crate::LanguageRegistry`], which assigns
/// the [`LanguageId`]. `id` is plain text's fixed id until then.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LanguageDescriptor {
    pub id: LanguageId,
    /// Display name, e.g. `Rust`.
    pub name: String,
    /// File extensions without the dot, matched case-insensitively.
    pub extensions: Vec<String>,
    /// Exact file names, matched case-insensitively. Checked before
    /// extensions.
    pub filenames: Vec<String>,
    /// Single-line comment marker, e.g. `//`.
    pub line_comment: Option<String>,
    /// Grammar key for syntax highlighting, e.g. `rust`.
    pub grammar: Option<String>,
    /// Language server to launch for this language.
    pub lsp: Option<LspCommand>,
}

impl LanguageDescriptor {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }

    pub fn with_extensions(
        mut self,
        extensions: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.extensions = extensions.into_iter().map(Into::into).collect();
        self
    }

    pub fn with_filenames(
        mut self,
        filenames: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.filenames = filenames.into_iter().map(Into::into).collect();
        self
    }

    pub fn with_line_comment(mut self, marker: impl Into<String>) -> Self {
        self.line_comment = Some(marker.into());
        self
    }

    pub fn with_grammar(mut self, grammar: impl Into<String>) -> Self {
        self.grammar = Some(grammar.into());
        self
    }

    pub fn with_lsp(mut self, lsp: LspCommand) -> Self {
        self.lsp = Some(lsp);
        self
    }

    /// The descriptor for plain text: no file matching, no grammar.
    pub fn plain_text() -> Self {
        Self::new("Plain Text")
    }
}
