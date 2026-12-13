//! Undo/redo history.
//!
//! Each entry stores the text it replaced and the text it inserted, so undo
//! is the inverse edit and redo is the original one. Consecutive typing or
//! deleting is merged into one entry until the group is broken by a cursor
//! move, a selection change, a save, or undo/redo.
//!
//! Every entry has a unique state id. The document is dirty when the current
//! state id differs from the id recorded at the last save, which stays exact
//! across undo and redo.

use crate::Selection;

/// How an edit may be grouped with the previous one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditKind {
    Insert,
    Delete,
    Other,
}

/// One reversible edit.
#[derive(Clone, Debug)]
pub struct Edit {
    pub id: u64,
    pub start: usize,
    pub removed: String,
    pub inserted: String,
    pub selection_before: Selection,
    pub selection_after: Selection,
}

#[derive(Clone, Debug, Default)]
pub struct History {
    undo: Vec<Edit>,
    redo: Vec<Edit>,
    next_id: u64,
    /// State id at the last save. `0` is the freshly loaded document.
    saved_id: u64,
    group_open: bool,
}

impl History {
    /// Record an edit that has already been applied.
    pub fn record(
        &mut self,
        kind: EditKind,
        start: usize,
        removed: &str,
        inserted: &str,
        before: Selection,
        after: Selection,
    ) {
        self.redo.clear();
        self.next_id += 1;
        let id = self.next_id;

        if self.group_open
            && let Some(last) = self.undo.last_mut()
        {
            let merges = match kind {
                EditKind::Insert => {
                    last.removed.is_empty()
                        && !last.inserted.is_empty()
                        && last.start + last.inserted.len() == start
                        && !inserted.contains('\n')
                        && !last.inserted.ends_with('\n')
                }
                EditKind::Delete => {
                    last.inserted.is_empty()
                        && !last.removed.is_empty()
                        && (start + removed.len() == last.start || start == last.start)
                }
                EditKind::Other => false,
            };

            if merges {
                match kind {
                    EditKind::Insert => last.inserted.push_str(inserted),
                    EditKind::Delete if start < last.start => {
                        last.removed.insert_str(0, removed);
                        last.start = start;
                    }
                    EditKind::Delete => last.removed.push_str(removed),
                    EditKind::Other => unreachable!("Other never merges"),
                }
                last.selection_after = after;
                last.id = id;
                return;
            }
        }

        self.group_open = matches!(kind, EditKind::Insert | EditKind::Delete);
        self.undo.push(Edit {
            id,
            start,
            removed: removed.to_string(),
            inserted: inserted.to_string(),
            selection_before: before,
            selection_after: after,
        });
    }

    /// Stop merging the next edit into the previous one.
    pub fn break_group(&mut self) {
        self.group_open = false;
    }

    pub fn undo(&mut self) -> Option<Edit> {
        let edit = self.undo.pop()?;
        self.redo.push(edit.clone());
        self.group_open = false;
        Some(edit)
    }

    pub fn redo(&mut self) -> Option<Edit> {
        let edit = self.redo.pop()?;
        self.undo.push(edit.clone());
        self.group_open = false;
        Some(edit)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Unique id of the current document state.
    pub fn current_id(&self) -> u64 {
        self.undo.last().map(|edit| edit.id).unwrap_or(0)
    }

    pub fn mark_saved(&mut self) {
        self.mark_saved_at(self.current_id());
    }

    /// Record an arbitrary state id as saved, for writes that captured the id
    /// before the save completed.
    pub fn mark_saved_at(&mut self, id: u64) {
        self.saved_id = id;
        self.group_open = false;
    }

    pub fn is_dirty(&self) -> bool {
        self.current_id() != self.saved_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Offset;

    fn caret(at: usize) -> Selection {
        Selection::caret(Offset::new(at))
    }

    #[test]
    fn undo_redo_round_trip() {
        let mut history = History::default();
        history.record(EditKind::Insert, 0, "", "abc", caret(0), caret(3));
        assert!(history.is_dirty());

        let edit = history.undo().expect("undo");
        assert_eq!(edit.inserted, "abc");
        assert!(!history.can_undo());
        assert!(history.can_redo());
        assert!(!history.is_dirty());

        history.redo().expect("redo");
        assert!(history.is_dirty());
    }

    #[test]
    fn consecutive_typing_merges_until_broken() {
        let mut history = History::default();
        history.record(EditKind::Insert, 0, "", "a", caret(0), caret(1));
        history.record(EditKind::Insert, 1, "", "b", caret(1), caret(2));

        let edit = history.undo().expect("undo");
        assert_eq!(edit.inserted, "ab");

        history.record(EditKind::Insert, 0, "", "a", caret(0), caret(1));
        history.break_group();
        history.record(EditKind::Insert, 1, "", "b", caret(1), caret(2));

        let edit = history.undo().expect("undo");
        assert_eq!(edit.inserted, "b");
        let edit = history.undo().expect("undo");
        assert_eq!(edit.inserted, "a");
    }

    #[test]
    fn a_new_edit_discards_redo() {
        let mut history = History::default();
        history.record(EditKind::Insert, 0, "", "a", caret(0), caret(1));
        history.undo();
        assert!(history.can_redo());

        history.record(EditKind::Insert, 0, "", "b", caret(0), caret(1));
        assert!(!history.can_redo());
    }

    #[test]
    fn saved_id_survives_undo_to_the_saved_state() {
        let mut history = History::default();
        history.record(EditKind::Insert, 0, "", "a", caret(0), caret(1));
        history.record(EditKind::Insert, 1, "", "b", caret(1), caret(2));
        history.mark_saved();
        assert!(!history.is_dirty());

        history.undo();
        assert!(history.is_dirty());

        history.redo();
        assert!(!history.is_dirty());
    }
}
