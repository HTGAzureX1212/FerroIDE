//! Text buffer with byte-offset edits.
//!
//! Backed by a `String` for now. Callers only use the methods here, so a rope
//! can replace the implementation without changing the editor or UI.

use std::ops::Range;

/// Clamp `index` down to the nearest UTF-8 character boundary.
pub fn clamp_char_boundary(text: &str, index: usize) -> usize {
    let mut index = index.min(text.len());
    while index > 0 && !text.is_char_boundary(index) {
        index -= 1;
    }
    index
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextBuffer {
    text: String,
}

impl TextBuffer {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub fn len(&self) -> usize {
        self.text.len()
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn into_string(self) -> String {
        self.text
    }

    pub fn slice(&self, range: Range<usize>) -> &str {
        let start = clamp_char_boundary(&self.text, range.start);
        let end = clamp_char_boundary(&self.text, range.end.max(start));
        &self.text[start..end]
    }

    /// Insert at a byte offset, clamped to a character boundary.
    pub fn insert(&mut self, at: usize, text: &str) {
        let at = clamp_char_boundary(&self.text, at);
        self.text.insert_str(at, text);
    }

    /// Delete a byte range, clamped to character boundaries.
    pub fn delete(&mut self, range: Range<usize>) {
        let start = clamp_char_boundary(&self.text, range.start);
        let end = clamp_char_boundary(&self.text, range.end.max(start));
        self.text.replace_range(start..end, "");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_and_delete_round_trip() {
        let mut buffer = TextBuffer::new("const x = 1;");

        buffer.insert(6, "mut ");
        assert_eq!(buffer.as_str(), "const mut x = 1;");

        buffer.delete(6..10);
        assert_eq!(buffer.as_str(), "const x = 1;");
    }

    #[test]
    fn edits_clamp_to_character_boundaries() {
        let mut buffer = TextBuffer::new("aé b");

        // "é" is two bytes: 1..3. Offset 2 is inside it, so it clamps to 1.
        buffer.insert(2, "X");
        assert_eq!(buffer.as_str(), "aXé b");

        // After the insert, byte 2 is a boundary, so "aX" is removed.
        buffer.delete(0..2);
        assert_eq!(buffer.as_str(), "é b");
    }

    #[test]
    fn out_of_range_offsets_are_clamped() {
        let mut buffer = TextBuffer::new("hello");

        buffer.insert(99, "!");
        assert_eq!(buffer.as_str(), "hello!");

        buffer.delete(3..99);
        assert_eq!(buffer.as_str(), "hel");

        assert_eq!(TextBuffer::new("hé").slice(0..99), "hé");
    }
}
