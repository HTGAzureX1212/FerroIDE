//! Document, buffer, and motion tests.

use ferroide_vfs::MemoryVfs;

use super::*;

fn fixture(name: &str) -> (MemoryVfs, VfsPath) {
    let root = VfsPath::new(
        std::env::temp_dir().join(format!("ferroide-editor-{}-{name}", std::process::id())),
    )
    .expect("absolute fixture root");
    let vfs = MemoryVfs::new(root.clone());
    vfs.create_dir_all(&root).expect("create fixture root");
    (vfs, root)
}

fn write(vfs: &MemoryVfs, root: &VfsPath, name: &str, bytes: &[u8]) -> VfsPath {
    let path = root.join(name).expect("join fixture file");
    vfs.write(&path, bytes).expect("write fixture file");
    path
}

#[test]
fn loads_text_and_tracks_edits() {
    let (vfs, root) = fixture("load-edit");
    let path = write(&vfs, &root, "main.rs", b"fn main() {}\n");

    let mut document = Document::load(&vfs, path).expect("load document");
    assert_eq!(document.title(), "main.rs");
    assert!(!document.is_dirty());
    assert_eq!(document.line_count(), 2);

    document.insert(Offset::new(3), "mut ");
    assert_eq!(document.text(), "fn mut main() {}\n");
    assert!(document.is_dirty());
    assert_eq!(document.line_count(), 2);

    document.delete(Offset::new(3)..Offset::new(7));
    assert_eq!(document.text(), "fn main() {}\n");
}

#[test]
fn saves_and_clears_dirty_state() {
    let (vfs, root) = fixture("save");
    let path = write(&vfs, &root, "notes.md", b"hello");

    let mut document = Document::load(&vfs, path.clone()).expect("load document");
    document.insert(Offset::new(5), " world");
    document.save(&vfs).expect("save document");

    assert!(!document.is_dirty());
    assert_eq!(vfs.read(&path).expect("read saved"), b"hello world");
}

#[test]
fn edits_during_an_in_flight_save_stay_dirty() {
    let (vfs, root) = fixture("in-flight");
    let path = write(&vfs, &root, "a.txt", b"a");

    let mut document = Document::load(&vfs, path).expect("load document");
    let written_id = document.history_id();
    document.insert(Offset::new(1), "b");
    document.mark_saved(written_id, 1, None);

    assert!(document.is_dirty());
}

#[test]
fn preserves_crlf_on_save() {
    let (vfs, root) = fixture("crlf");
    let path = write(&vfs, &root, "a.txt", b"one\r\ntwo\r\n");

    let mut document = Document::load(&vfs, path.clone()).expect("load document");
    assert_eq!(document.text(), "one\ntwo\n");
    assert_eq!(document.line_ending(), LineEnding::Crlf);

    document.insert(Offset::new(3), "!");
    document.save(&vfs).expect("save document");

    assert_eq!(vfs.read(&path).expect("read saved"), b"one!\r\ntwo\r\n");
}

#[test]
fn rejects_binary_and_invalid_utf8() {
    let (vfs, root) = fixture("binary");
    let binary = write(&vfs, &root, "image.bin", b"abc\0def");
    let invalid = write(&vfs, &root, "bad.txt", &[0xFF, 0xFE]);

    let error = Document::load(&vfs, binary).expect_err("binary file");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);

    let error = Document::load(&vfs, invalid).expect_err("invalid utf-8");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
}

#[test]
fn converts_between_offsets_and_positions() {
    let (vfs, root) = fixture("positions");
    let path = write(&vfs, &root, "a.txt", b"ab\ncd\nef");

    let mut document = Document::load(&vfs, path).expect("load document");
    assert_eq!(document.cursor_position(), Position::new(0, 0));
    assert_eq!(document.offset_of(Position::new(1, 1)), Offset::new(4));

    document.set_selection(Selection::caret(Offset::new(7)));
    assert_eq!(document.cursor_position(), Position::new(2, 1));
}

#[test]
fn cursor_movement_is_utf8_aware() {
    let (vfs, root) = fixture("cursor-utf8");
    let path = write(&vfs, &root, "a.txt", "héllo".as_bytes());
    let mut document = Document::load(&vfs, path).expect("load document");

    document.move_cursor(Motion::Right, false);
    assert_eq!(document.selection().head, Offset::new(1));
    document.move_cursor(Motion::Right, false);
    assert_eq!(document.selection().head, Offset::new(3)); // after é
    document.move_cursor(Motion::Left, false);
    assert_eq!(document.selection().head, Offset::new(1));
}

#[test]
fn vertical_movement_keeps_the_preferred_column() {
    let (vfs, root) = fixture("vertical");
    let path = write(&vfs, &root, "a.txt", b"abcdef\nxy\nabcdef");
    let mut document = Document::load(&vfs, path).expect("load document");

    document.set_selection(Selection::caret(Offset::new(5)));
    document.move_cursor(Motion::Down, false);
    assert_eq!(document.cursor_position(), Position::new(1, 2));
    document.move_cursor(Motion::Down, false);
    assert_eq!(document.cursor_position(), Position::new(2, 5));
}

#[test]
fn word_motion_and_selection_extension() {
    let (vfs, root) = fixture("words");
    let path = write(&vfs, &root, "a.txt", b"let value = 42;");
    let mut document = Document::load(&vfs, path).expect("load document");

    document.move_cursor(Motion::WordRight, false);
    assert_eq!(document.selection().head, Offset::new(3));
    document.move_cursor(Motion::WordRight, false);
    assert_eq!(document.selection().head, Offset::new(9));

    document.set_selection(Selection::caret(Offset::ZERO));
    document.move_cursor(Motion::Right, true);
    document.move_cursor(Motion::Right, true);
    assert_eq!(document.selection().range(), 0..2);

    document.move_cursor(Motion::Left, false);
    assert_eq!(document.selection(), Selection::caret(Offset::ZERO));
}

#[test]
fn editing_replaces_selections_and_updates_lines() {
    let (vfs, root) = fixture("editing");
    let path = write(&vfs, &root, "a.txt", b"one\ntwo");
    let mut document = Document::load(&vfs, path).expect("load document");

    document.set_selection(Selection::new(Offset::new(0), Offset::new(3)));
    document.insert_text("1");
    assert_eq!(document.text(), "1\ntwo");
    assert_eq!(document.line_count(), 2);
    assert_eq!(document.cursor_position(), Position::new(0, 1));

    document.set_selection(Selection::caret(Offset::new(2)));
    document.backspace();
    assert_eq!(document.text(), "1two");
    assert_eq!(document.line_count(), 1);

    document.set_selection(Selection::caret(Offset::new(0)));
    document.delete_forward();
    assert_eq!(document.text(), "two");

    document.select_all();
    document.insert_text("");
    assert_eq!(document.text(), "");
    assert_eq!(document.line_count(), 1);
}

#[test]
fn undo_redo_restores_text_and_selection() {
    let (vfs, root) = fixture("undo");
    let path = write(&vfs, &root, "a.txt", b"hello");
    let mut document = Document::load(&vfs, path).expect("load document");

    document.set_selection(Selection::caret(Offset::new(5)));
    document.insert_text(" world");
    assert_eq!(document.text(), "hello world");
    assert!(document.can_undo());

    assert!(document.undo());
    assert_eq!(document.text(), "hello");
    assert_eq!(document.selection(), Selection::caret(Offset::new(5)));
    assert!(!document.is_dirty());

    assert!(document.redo());
    assert_eq!(document.text(), "hello world");
    assert!(document.is_dirty());

    assert!(document.undo());
    assert!(!document.can_undo());
    assert_eq!(document.text(), "hello");
}

#[test]
fn typing_groups_until_cursor_moves() {
    let (vfs, root) = fixture("undo-groups");
    let path = write(&vfs, &root, "a.txt", b"");
    let mut document = Document::load(&vfs, path).expect("load document");

    document.insert_text("a");
    document.insert_text("b");
    document.insert_text("c");
    document.undo();
    assert_eq!(document.text(), "");

    document.insert_text("x");
    document.move_cursor(Motion::Left, false);
    document.insert_text("y");
    document.undo();
    assert_eq!(document.text(), "x");
    document.undo();
    assert_eq!(document.text(), "");
}

#[test]
fn undo_spans_multiple_lines() {
    let (vfs, root) = fixture("undo-lines");
    let path = write(&vfs, &root, "a.txt", b"one\ntwo");
    let mut document = Document::load(&vfs, path).expect("load document");

    document.select_all();
    document.insert_text("a\nb\nc");
    assert_eq!(document.line_count(), 3);

    document.undo();
    assert_eq!(document.text(), "one\ntwo");
    assert_eq!(document.line_count(), 2);
}

#[test]
fn dirty_state_tracks_undo_after_save() {
    let (vfs, root) = fixture("undo-save");
    let path = write(&vfs, &root, "a.txt", b"a");
    let mut document = Document::load(&vfs, path).expect("load document");

    document.insert_text("b");
    document.save(&vfs).expect("save document");
    assert!(!document.is_dirty());

    document.undo();
    assert!(document.is_dirty());

    document.redo();
    assert!(!document.is_dirty());
}

#[test]
fn double_click_selects_words_and_punctuation_runs() {
    let (vfs, root) = fixture("select-word");
    let path = write(&vfs, &root, "a.txt", b"let value_1 = 42;");
    let mut document = Document::load(&vfs, path).expect("load document");

    document.select_word_at(Offset::new(6));
    assert_eq!(document.selected_text(), "value_1");

    document.select_word_at(Offset::new(12));
    assert_eq!(document.selected_text(), " = ");

    document.select_word_at(Offset::new(3));
    assert_eq!(document.selected_text(), "let");
}

#[test]
fn detects_external_changes() {
    let (vfs, root) = fixture("external");
    let path = write(&vfs, &root, "a.txt", b"a");

    let document = Document::load(&vfs, path.clone()).expect("load document");
    assert!(
        !document
            .has_external_changes(&vfs)
            .expect("check external changes")
    );

    vfs.write(&path, b"changed by someone else")
        .expect("modify file");
    assert!(
        document
            .has_external_changes(&vfs)
            .expect("check external changes")
    );
}

#[test]
fn finds_non_overlapping_matches() {
    let (vfs, root) = fixture("find");
    let path = write(&vfs, &root, "a.txt", b"aaa aa aaaa");
    let document = Document::load(&vfs, path).expect("load document");

    assert_eq!(document.find_all("aa", true), vec![0..2, 4..6, 7..9, 9..11]);
    assert_eq!(
        document.find_all("Aa", true),
        Vec::<std::ops::Range<usize>>::new()
    );
    assert_eq!(
        document.find_all("Aa", false),
        vec![0..2, 4..6, 7..9, 9..11]
    );
    assert!(document.find_all("", true).is_empty());
    assert!(document.find_all("zzz", true).is_empty());
}

#[test]
fn find_and_replace_range_edit_the_document() {
    let (vfs, root) = fixture("find-replace");
    let path = write(&vfs, &root, "a.txt", b"one two one");
    let mut document = Document::load(&vfs, path).expect("load document");

    let matches = document.find_all("one", true);
    assert_eq!(matches.len(), 2);

    // Replace from the end so earlier ranges stay valid.
    for range in matches.into_iter().rev() {
        document.replace_range(Offset::new(range.start)..Offset::new(range.end), "1");
    }
    assert_eq!(document.text(), "1 two 1");

    // Replacements were applied back-to-front, so undo unwinds them
    // front-to-back.
    document.undo();
    assert_eq!(document.text(), "one two 1");
    document.undo();
    assert_eq!(document.text(), "one two one");
}
