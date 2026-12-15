//! A text document backed by the VFS.
//!
//! - [`line_ending`]: LF/CRLF detection and conversion
//! - [`motion`]: cursor motions and character/word stepping

mod line_ending;
mod motion;

use std::{io, ops::Range, time::SystemTime};

use ferroide_vfs::{Vfs, VfsPath};
pub use line_ending::LineEnding;
pub use motion::Motion;
use motion::{is_word_char, next_boundary, prev_boundary, word_left, word_right};

use crate::{
    EditKind, History, LineIndex, Offset, Position, Selection, TextBuffer,
    buffer::clamp_char_boundary,
};

/// Files larger than this open as an error instead of into the editor.
pub const MAX_FILE_SIZE: u64 = 16 * 1024 * 1024;

/// Bytes inspected when deciding whether a file is binary.
const BINARY_SNIFF_LEN: usize = 8 * 1024;

/// An open text document.
///
/// `revision` increments on every buffer mutation and is used to detect edits
/// made while a save is in flight. `is_dirty` comes from the undo history's
/// saved state id, so it stays exact across undo and redo.
#[derive(Clone, Debug)]
pub struct Document {
    path: Option<VfsPath>,
    title: String,
    buffer: TextBuffer,
    line_index: LineIndex,
    selection: Selection,
    /// Column kept while moving vertically through shorter lines.
    preferred_column: Option<usize>,
    line_ending: LineEnding,
    revision: u64,
    history: History,
    saved_len: u64,
    saved_modified: Option<SystemTime>,
}

impl Document {
    /// Read and decode a file through the VFS.
    ///
    /// Rejects directories, files over [`MAX_FILE_SIZE`], binary content, and
    /// invalid UTF-8.
    pub fn load(vfs: &dyn Vfs, path: VfsPath) -> io::Result<Self> {
        let metadata = vfs.metadata(&path)?;
        if !metadata.kind.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("not a file: {}", path.display()),
            ));
        }
        if metadata.len > MAX_FILE_SIZE {
            return Err(too_large(&path));
        }

        let bytes = vfs.read(&path)?;
        if bytes.len() as u64 > MAX_FILE_SIZE {
            return Err(too_large(&path));
        }
        if bytes.iter().take(BINARY_SNIFF_LEN).any(|byte| *byte == 0) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("not a text file: {}", path.display()),
            ));
        }

        let raw = String::from_utf8(bytes).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("not UTF-8: {}", path.display()),
            )
        })?;

        let line_ending = LineEnding::detect(&raw);
        let text = line_ending.to_lf(raw);
        let title = title_for(&path);

        Ok(Self {
            path: Some(path),
            title,
            line_index: LineIndex::new(&text),
            buffer: TextBuffer::new(text),
            selection: Selection::caret(Offset::ZERO),
            preferred_column: None,
            line_ending,
            revision: 0,
            history: History::default(),
            saved_len: metadata.len,
            saved_modified: metadata.modified,
        })
    }

    pub fn path(&self) -> Option<&VfsPath> {
        self.path.as_ref()
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn text(&self) -> &str {
        self.buffer.as_str()
    }

    pub fn line_ending(&self) -> LineEnding {
        self.line_ending
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn is_dirty(&self) -> bool {
        self.history.is_dirty()
    }

    /// Unique id of the current undo state, for save bookkeeping.
    pub fn history_id(&self) -> u64 {
        self.history.current_id()
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    pub fn line_count(&self) -> usize {
        self.line_index.line_count()
    }

    pub fn selection(&self) -> Selection {
        self.selection
    }

    pub fn set_selection(&mut self, selection: Selection) {
        self.selection = selection;
        self.preferred_column = None;
        self.history.break_group();
        self.clamp_selection();
    }

    pub fn selected_text(&self) -> &str {
        self.buffer.slice(self.selection.range())
    }

    /// Drop the selection, keeping the cursor at the head.
    pub fn collapse_selection(&mut self) {
        self.selection = Selection::caret(self.selection.head);
        self.preferred_column = None;
        self.history.break_group();
    }

    pub fn select_all(&mut self) {
        self.selection = Selection::new(Offset::ZERO, Offset::new(self.buffer.len()));
        self.preferred_column = None;
        self.history.break_group();
    }

    /// Select the word (letters, digits, `_`) around a byte offset.
    ///
    /// On non-word characters this selects the run of them instead, matching
    /// double-click behavior in common editors.
    pub fn select_word_at(&mut self, at: Offset) {
        let text = self.buffer.as_str();
        let at = clamp_char_boundary(text, at.get());

        let char_before = text[..at].chars().next_back();
        let char_after = text[at..].chars().next();
        let is_word = char_before.or(char_after).is_some_and(is_word_char);

        let mut start = at;
        while start > 0 {
            let previous = prev_boundary(text, start);
            let character = text[previous..start].chars().next().unwrap_or(' ');
            if is_word_char(character) != is_word {
                break;
            }
            start = previous;
        }

        let mut end = at;
        while end < text.len() {
            let next = next_boundary(text, end);
            let character = text[end..next].chars().next().unwrap_or(' ');
            if is_word_char(character) != is_word {
                break;
            }
            end = next;
        }

        self.selection = Selection::new(Offset::new(start), Offset::new(end));
        self.preferred_column = None;
        self.history.break_group();
    }

    /// The byte range of a line, excluding its newline.
    pub fn line_range(&self, line: usize) -> Range<usize> {
        let start = self
            .line_index
            .line_start(line)
            .unwrap_or_else(|| self.buffer.len());
        start..self.line_index.line_end(line, self.text())
    }

    /// Move the cursor. With `extend`, the anchor stays put and the
    /// selection grows.
    pub fn move_cursor(&mut self, motion: Motion, extend: bool) {
        let range = self.selection.range();
        if !extend && range.start != range.end {
            match motion {
                Motion::Left => {
                    self.selection = Selection::caret(Offset::new(range.start));
                    self.preferred_column = None;
                    self.history.break_group();
                    return;
                }
                Motion::Right => {
                    self.selection = Selection::caret(Offset::new(range.end));
                    self.preferred_column = None;
                    self.history.break_group();
                    return;
                }
                _ => {}
            }
        }

        let head = self.selection.head.get();
        let target = match motion {
            Motion::Left => prev_boundary(self.text(), head),
            Motion::Right => next_boundary(self.text(), head),
            Motion::WordLeft => word_left(self.text(), head),
            Motion::WordRight => word_right(self.text(), head),
            Motion::LineStart => {
                let line = self.line_index.line_col(head, self.text()).line;
                self.line_index.line_start(line).unwrap_or(0)
            }
            Motion::LineEnd => {
                let line = self.line_index.line_col(head, self.text()).line;
                self.line_index.line_end(line, self.text())
            }
            Motion::DocumentStart => 0,
            Motion::DocumentEnd => self.buffer.len(),
            Motion::Up | Motion::Down => {
                let position = {
                    let text = self.text();
                    self.line_index.line_col(head, text)
                };
                let column = self.preferred_column.unwrap_or(position.column);
                let line = if motion == Motion::Up {
                    position.line.saturating_sub(1)
                } else {
                    (position.line + 1).min(self.line_index.line_count().saturating_sub(1))
                };
                let target = {
                    let text = self.text();
                    self.line_index.offset(Position::new(line, column), text)
                };
                self.preferred_column = Some(column);
                target
            }
        };

        if !matches!(motion, Motion::Up | Motion::Down) {
            self.preferred_column = None;
        }

        let anchor = if extend {
            self.selection.anchor
        } else {
            Offset::new(target)
        };
        self.selection = Selection::new(anchor, Offset::new(target));
        self.history.break_group();
        self.clamp_selection();
    }

    /// All non-overlapping matches of `query`, in document order.
    ///
    /// Matching is case-insensitive unless `case_sensitive` is set. Case
    /// folding is ASCII-only, which covers code identifiers and keywords
    /// without risking byte offsets from Unicode case mappings.
    pub fn find_all(&self, query: &str, case_sensitive: bool) -> Vec<Range<usize>> {
        if query.is_empty() {
            return Vec::new();
        }

        let text = self.text();
        let mut matches = Vec::new();
        let mut at = 0;

        while at < text.len() {
            if let Some(end) = match_at(text, at, query, case_sensitive) {
                matches.push(at..end);
                at = end;
            } else {
                at = next_boundary(text, at);
            }
        }

        matches
    }

    /// Replace a byte range, recorded in undo history.
    pub fn replace_range(&mut self, range: Range<Offset>, text: &str) {
        self.replace(range.start.get()..range.end.get(), text);
    }

    /// Replace the selection (or insert at the caret) with `text`.
    pub fn insert_text(&mut self, text: &str) {
        let range = self.selection.range();
        self.replace(range, text);
    }

    /// Delete the selection, or one character before the caret.
    pub fn backspace(&mut self) {
        let range = self.selection.range();
        if range.start != range.end {
            self.replace(range, "");
        } else if range.start > 0 {
            let start = prev_boundary(self.text(), range.start);
            self.replace(start..range.start, "");
        }
    }

    /// Delete the selection, or one character after the caret.
    pub fn delete_forward(&mut self) {
        let range = self.selection.range();
        if range.start != range.end {
            self.replace(range, "");
        } else if range.end < self.buffer.len() {
            let end = next_boundary(self.text(), range.end);
            self.replace(range.end..end, "");
        }
    }

    /// The cursor (selection head) as a display position.
    pub fn cursor_position(&self) -> Position {
        self.line_index
            .line_col(self.selection.head.get(), self.text())
    }

    pub fn position_of(&self, offset: Offset) -> Position {
        self.line_index.line_col(offset.get(), self.text())
    }

    pub fn offset_of(&self, position: Position) -> Offset {
        Offset::new(self.line_index.offset(position, self.text()))
    }

    /// Insert text at a byte offset.
    pub fn insert(&mut self, at: Offset, text: &str) {
        if text.is_empty() {
            return;
        }

        let at = clamp_char_boundary(self.buffer.as_str(), at.get());
        let before = self.selection;
        self.buffer.insert(at, text);
        self.line_index.edit(at, at, text);
        self.revision += 1;
        self.preferred_column = None;
        self.clamp_selection();
        self.history
            .record(EditKind::Other, at, "", text, before, self.selection);
    }

    /// Delete a byte range.
    pub fn delete(&mut self, range: Range<Offset>) {
        let start = clamp_char_boundary(self.buffer.as_str(), range.start.get());
        let end = clamp_char_boundary(self.buffer.as_str(), range.end.get().max(start));
        if start == end {
            return;
        }

        let removed = self.buffer.slice(start..end).to_string();
        let before = self.selection;
        self.buffer.delete(start..end);
        self.line_index.edit(start, end, "");
        self.revision += 1;
        self.preferred_column = None;
        self.clamp_selection();
        self.history
            .record(EditKind::Other, start, &removed, "", before, self.selection);
    }

    /// The document text with its original line endings, ready to write.
    pub fn serialized_text(&self) -> String {
        self.line_ending.to_file_text(self.text())
    }

    /// Write the document to its path.
    pub fn save(&mut self, vfs: &dyn Vfs) -> io::Result<()> {
        let path = self
            .path
            .clone()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "document has no path"))?;
        let history_id = self.history.current_id();
        let text = self.serialized_text();

        vfs.write(&path, text.as_bytes())?;
        let metadata = vfs.metadata(&path)?;
        self.mark_saved(history_id, metadata.len, metadata.modified);
        Ok(())
    }

    /// Point the document at a new path and write it there.
    pub fn save_as(&mut self, vfs: &dyn Vfs, path: VfsPath) -> io::Result<()> {
        self.title = title_for(&path);
        self.path = Some(path);
        self.save(vfs)
    }

    /// Record that the document state with `history_id` was written to disk.
    ///
    /// Edits made while the write was in flight keep the document dirty,
    /// because they have a different state id.
    pub fn mark_saved(&mut self, history_id: u64, len: u64, modified: Option<SystemTime>) {
        self.history.mark_saved_at(history_id);
        self.saved_len = len;
        self.saved_modified = modified;
    }

    /// Whether the file on disk changed since it was loaded or saved.
    pub fn has_external_changes(&self, vfs: &dyn Vfs) -> io::Result<bool> {
        let Some(path) = self.path.as_ref() else {
            return Ok(false);
        };
        let metadata = vfs.metadata(path)?;
        let modified_changed =
            metadata.modified.is_some() && metadata.modified != self.saved_modified;

        Ok(metadata.len != self.saved_len || modified_changed)
    }

    fn replace(&mut self, range: Range<usize>, text: &str) {
        let start = clamp_char_boundary(self.buffer.as_str(), range.start);
        let end = clamp_char_boundary(self.buffer.as_str(), range.end.max(start));
        let removed = self.buffer.slice(start..end).to_string();
        if removed.is_empty() && text.is_empty() {
            return;
        }

        let before = self.selection;
        let kind = if before.is_caret() {
            if text.is_empty() {
                EditKind::Delete
            } else if removed.is_empty() {
                EditKind::Insert
            } else {
                EditKind::Other
            }
        } else {
            EditKind::Other
        };

        self.buffer.delete(start..end);
        self.buffer.insert(start, text);
        self.line_index.edit(start, end, text);
        self.revision += 1;

        let caret = start + text.len();
        self.selection = Selection::caret(Offset::new(caret));
        self.preferred_column = None;
        self.clamp_selection();
        self.history
            .record(kind, start, &removed, text, before, self.selection);
    }

    /// Undo the last edit. Returns false when there is nothing to undo.
    pub fn undo(&mut self) -> bool {
        let Some(edit) = self.history.undo() else {
            return false;
        };

        let end = edit.start + edit.inserted.len();
        self.buffer.delete(edit.start..end);
        self.buffer.insert(edit.start, &edit.removed);
        self.line_index.edit(edit.start, end, &edit.removed);
        self.revision += 1;
        self.selection = edit.selection_before;
        self.preferred_column = None;
        self.clamp_selection();
        true
    }

    /// Redo the last undone edit. Returns false when there is nothing to redo.
    pub fn redo(&mut self) -> bool {
        let Some(edit) = self.history.redo() else {
            return false;
        };

        let end = edit.start + edit.removed.len();
        self.buffer.delete(edit.start..end);
        self.buffer.insert(edit.start, &edit.inserted);
        self.line_index.edit(edit.start, end, &edit.inserted);
        self.revision += 1;
        self.selection = edit.selection_after;
        self.preferred_column = None;
        self.clamp_selection();
        true
    }

    fn clamp_selection(&mut self) {
        let len = self.buffer.len();
        let text = self.buffer.as_str();
        let anchor = clamp_char_boundary(text, self.selection.anchor.get().min(len));
        let head = clamp_char_boundary(text, self.selection.head.get().min(len));
        self.selection = Selection::new(Offset::new(anchor), Offset::new(head));
    }
}

/// Match `query` at `at`, returning the end offset.
fn match_at(text: &str, at: usize, query: &str, case_sensitive: bool) -> Option<usize> {
    let mut rest = &text[at..];

    for needle in query.chars() {
        let haystack = rest.chars().next()?;
        let matches = if case_sensitive {
            haystack == needle
        } else {
            haystack.eq_ignore_ascii_case(&needle)
        };
        if !matches {
            return None;
        }
        rest = &rest[haystack.len_utf8()..];
    }

    Some(text.len() - rest.len())
}

fn title_for(path: &VfsPath) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

fn too_large(path: &VfsPath) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!(
            "file is too large to open ({} MB limit): {}",
            MAX_FILE_SIZE / (1024 * 1024),
            path.display()
        ),
    )
}

#[cfg(test)]
mod tests;
