//! Cursor motions and the character/word stepping behind them.

/// A cursor motion, independent of key bindings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Left,
    Right,
    Up,
    Down,
    LineStart,
    LineEnd,
    WordLeft,
    WordRight,
    DocumentStart,
    DocumentEnd,
}

pub(crate) fn prev_boundary(text: &str, at: usize) -> usize {
    let at = at.min(text.len());
    text[..at]
        .char_indices()
        .next_back()
        .map(|(index, _)| index)
        .unwrap_or(0)
}

pub(crate) fn next_boundary(text: &str, at: usize) -> usize {
    let at = at.min(text.len());
    text[at..]
        .chars()
        .next()
        .map(|character| at + character.len_utf8())
        .unwrap_or(text.len())
}

pub(crate) fn is_word_char(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

pub(crate) fn word_left(text: &str, at: usize) -> usize {
    let mut index = at.min(text.len());

    while let Some((position, character)) = text[..index].char_indices().next_back() {
        if is_word_char(character) {
            break;
        }
        index = position;
    }
    while let Some((position, character)) = text[..index].char_indices().next_back() {
        if !is_word_char(character) {
            break;
        }
        index = position;
    }

    index
}

pub(crate) fn word_right(text: &str, at: usize) -> usize {
    let mut index = at.min(text.len());

    for character in text[index..].chars() {
        if is_word_char(character) {
            break;
        }
        index += character.len_utf8();
    }
    for character in text[index..].chars() {
        if !is_word_char(character) {
            break;
        }
        index += character.len_utf8();
    }

    index
}
