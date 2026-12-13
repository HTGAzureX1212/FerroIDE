//! Line start index with incremental updates.
//!
//! `line_starts` always begins with 0 and holds the byte offset of each line.
//! A trailing newline produces a final empty line, matching `str::split('\n')`.

use crate::Position;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LineIndex {
    line_starts: Vec<usize>,
}

impl LineIndex {
    pub fn new(text: &str) -> Self {
        let mut line_starts = Vec::with_capacity(text.lines().count() + 1);
        line_starts.push(0);
        line_starts.extend(
            text.bytes()
                .enumerate()
                .filter(|(_, byte)| *byte == b'\n')
                .map(|(index, _)| index + 1),
        );
        Self { line_starts }
    }

    pub fn line_count(&self) -> usize {
        self.line_starts.len()
    }

    pub fn line_start(&self, line: usize) -> Option<usize> {
        self.line_starts.get(line).copied()
    }

    /// The byte offset where `line` ends, excluding its newline.
    pub fn line_end(&self, line: usize, text: &str) -> usize {
        match self.line_starts.get(line + 1) {
            Some(next) => (next - 1).min(text.len()),
            None => text.len(),
        }
    }

    /// Convert a byte offset into a line and character column.
    pub fn line_col(&self, offset: usize, text: &str) -> Position {
        let offset = offset.min(text.len());
        let line = self
            .line_starts
            .partition_point(|start| *start <= offset)
            .saturating_sub(1);
        let line_start = self.line_starts[line];
        let column = text[line_start..offset].chars().count();
        Position::new(line, column)
    }

    /// Convert a line and character column into a byte offset.
    pub fn offset(&self, position: Position, text: &str) -> usize {
        let Some(line_start) = self.line_start(position.line) else {
            return text.len();
        };
        let line_end = self.line_end(position.line, text);
        let line = &text[line_start..line_end];

        line.char_indices()
            .nth(position.column)
            .map(|(index, _)| line_start + index)
            .unwrap_or(line_end)
    }

    /// Apply an edit that replaced `start..old_end` with `inserted`.
    ///
    /// `start` and `old_end` are byte offsets in the buffer after the edit was
    /// applied, and must be clamped by the caller to valid positions. They are
    /// deliberately not clamped here: an offset inside the last line is
    /// greater than the last line start, and clamping it there would record
    /// inserted newlines at the wrong position.
    pub fn edit(&mut self, start: usize, old_end: usize, inserted: &str) {
        if self.line_starts.is_empty() {
            self.line_starts.push(0);
        }
        let old_end = old_end.max(start);

        let first = self.line_starts.partition_point(|line| *line <= start) - 1;
        let tail_index = self.line_starts.partition_point(|line| *line <= old_end);
        let tail = self.line_starts.split_off(tail_index);
        self.line_starts.truncate(first + 1);
        let mut last = self.line_starts[first];
        for (index, byte) in inserted.bytes().enumerate() {
            if byte == b'\n' {
                let line_start = start + index + 1;
                if line_start != last {
                    self.line_starts.push(line_start);
                    last = line_start;
                }
            }
        }

        let delta = inserted.len() as isize - (old_end - start) as isize;
        for line_start in tail {
            let shifted = line_start as isize + delta;
            if shifted < 0 {
                continue;
            }
            let shifted = shifted as usize;
            if shifted != last {
                self.line_starts.push(shifted);
                last = shifted;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TextBuffer;

    #[test]
    fn indexes_lines_including_a_trailing_empty_line() {
        let text = "a\nbb\nccc";
        let index = LineIndex::new(text);
        assert_eq!(index.line_count(), 3);
        assert_eq!(index.line_start(0), Some(0));
        assert_eq!(index.line_start(1), Some(2));
        assert_eq!(index.line_start(2), Some(5));
        assert_eq!(index.line_end(1, text), 4);

        let text = "a\n";
        let index = LineIndex::new(text);
        assert_eq!(index.line_count(), 2);
        assert_eq!(index.line_start(1), Some(2));
    }

    #[test]
    fn converts_between_offsets_and_positions() {
        let text = "a\nbb\nccc";
        let index = LineIndex::new(text);

        assert_eq!(index.line_col(0, text), Position::new(0, 0));
        assert_eq!(index.line_col(2, text), Position::new(1, 0));
        assert_eq!(index.line_col(4, text), Position::new(1, 2));
        assert_eq!(index.line_col(5, text), Position::new(2, 0));
        assert_eq!(index.line_col(8, text), Position::new(2, 3));
        assert_eq!(index.line_col(99, text), Position::new(2, 3));

        assert_eq!(index.offset(Position::new(1, 2), text), 4);
        assert_eq!(index.offset(Position::new(2, 99), text), 8);
        assert_eq!(index.offset(Position::new(99, 0), text), 8);
    }

    #[test]
    fn columns_count_characters_not_bytes() {
        let text = "éé\nx";
        let index = LineIndex::new(text);

        // "é" is two bytes; the second é ends at byte 4.
        assert_eq!(index.line_col(4, text), Position::new(0, 2));
        assert_eq!(index.offset(Position::new(0, 2), text), 4);
    }

    #[test]
    fn edits_inside_the_last_line_match_a_full_rebuild() {
        let mut buffer = TextBuffer::new("a\nbbb");
        let mut index = LineIndex::new(buffer.as_str());

        // Offset 3 is inside the last line, past its start (2).
        buffer.insert(3, "\ncc");
        index.edit(3, 3, "\ncc");
        assert_eq!(index, LineIndex::new(buffer.as_str()));

        buffer.delete(2..5);
        index.edit(2, 5, "");
        assert_eq!(index, LineIndex::new(buffer.as_str()));
    }

    #[test]
    fn incremental_edits_match_a_full_rebuild() {
        let mut buffer = TextBuffer::new("one\ntwo\nthree\n");
        let mut index = LineIndex::new(buffer.as_str());

        let edits: &[(usize, usize, &str)] = &[
            (0, 0, "zero\n"),
            (8, 12, "\n"),
            (5, 5, "X\nY"),
            (0, 3, ""),
            (2, 5, "\n\n\n"),
        ];

        for (start, end, inserted) in edits {
            buffer.delete(*start..*end);
            buffer.insert(*start, inserted);
            index.edit(*start, *end, inserted);
            assert_eq!(index, LineIndex::new(buffer.as_str()));
        }
    }
}
