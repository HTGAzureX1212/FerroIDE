//! Tree-sitter highlighting for the active document.
//!
//! The grammar comes from the language registry's descriptor. Parsing happens
//! on the UI thread when the document revision changes, with a short timeout;
//! styling a visible byte range is cached inside the highlighter.

use std::{cell::RefCell, ops::Range, time::Duration};

use ferroide_editor::{Document, DocumentId};
use gpui_kit::{
    HighlightStyle,
    component::{
        Rope,
        highlighter::{HighlightTheme, SyntaxHighlighter},
    },
};

/// A parse budget per update, so a huge file cannot stall a frame.
const PARSE_TIMEOUT: Duration = Duration::from_millis(16);

/// Highlighting state for one open document.
pub struct HighlighterState {
    document: DocumentId,
    revision: u64,
    syntax: SyntaxHighlighter,
}

impl HighlighterState {
    pub fn new(document: DocumentId) -> Self {
        Self {
            document,
            revision: u64::MAX,
            syntax: SyntaxHighlighter::new("text"),
        }
    }

    /// Re-parse if needed, then return styles for a byte range.
    ///
    /// The returned ranges cover `range` completely, gaps included.
    pub fn styles(
        &mut self,
        document_id: DocumentId,
        document: &Document,
        grammar: &str,
        range: Range<usize>,
        theme: &HighlightTheme,
    ) -> Vec<(Range<usize>, HighlightStyle)> {
        if self.document != document_id {
            self.document = document_id;
            self.revision = u64::MAX;
        }
        if self.syntax.language().as_ref() != grammar {
            self.syntax = SyntaxHighlighter::new(grammar);
            self.revision = u64::MAX;
        }
        if self.revision != document.revision() {
            self.revision = document.revision();
            self.syntax
                .update(None, &Rope::from_str(document.text()), Some(PARSE_TIMEOUT));
        }

        self.syntax.styles(&range, theme)
    }
}

/// Shared highlighting cache for the editor view.
pub type HighlighterCache = RefCell<Option<HighlighterState>>;

/// Create an empty highlighting cache.
pub fn cache() -> HighlighterCache {
    RefCell::new(None)
}

#[cfg(test)]
mod tests {
    use ferroide_editor::EditorState;
    use ferroide_vfs::{MemoryVfs, Vfs};
    use gpui_kit::component::highlighter::HighlightTheme;

    use super::*;

    #[test]
    fn highlights_rust_with_the_bundled_grammar() {
        let root = std::env::temp_dir().join(format!("ferroide-highlight-{}", std::process::id()));
        let vfs = MemoryVfs::new(ferroide_vfs::VfsPath::new(&root).expect("absolute root"));
        vfs.create_dir_all(vfs.root()).expect("create root");
        let path = root.join("main.rs");
        vfs.write(
            &ferroide_vfs::VfsPath::new(&path).expect("absolute path"),
            b"fn main() { let value = 42; }",
        )
        .expect("write file");

        let mut editor = EditorState::default();
        let id = editor.open(
            Document::load(
                &vfs,
                ferroide_vfs::VfsPath::new(&path).expect("absolute path"),
            )
            .expect("load document"),
        );
        let document = editor.document(id).expect("document");

        let mut state = HighlighterState::new(id);
        let range = 0..document.text().len();
        let styles = state.styles(
            id,
            document,
            "rust",
            range.clone(),
            &HighlightTheme::default_dark(),
        );

        // Coverage is complete and at least one token got a syntax color.
        assert_eq!(styles.first().map(|(span, _)| span.start), Some(0));
        assert_eq!(styles.last().map(|(span, _)| span.end), Some(range.end));
        assert!(
            styles.iter().any(|(_, style)| style.color.is_some()),
            "no syntax colors: is the rust grammar enabled?"
        );
    }
}
