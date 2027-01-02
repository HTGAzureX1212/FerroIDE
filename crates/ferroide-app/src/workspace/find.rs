//! Find and replace state for the editor.
//!
//! Matches are recomputed by UI-thread operations (typing, edits, navigation)
//! and stored on [`FindState`], so rendering never has to search the document.

use std::ops::Range;

use ferroide_editor::{Offset, Selection};
use gpui_kit::App;

use crate::workspace::{Workspace, lsp};

/// Which find field receives typed input.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FindField {
    #[default]
    Query,
    Replace,
}

/// State of the find/replace bar.
#[derive(Default)]
pub struct FindState {
    pub open: bool,
    pub replace_visible: bool,
    pub query: String,
    pub replacement: String,
    /// Byte caret in the query field.
    pub query_caret: usize,
    /// Byte caret in the replace field.
    pub replace_caret: usize,
    pub focus: FindField,
    /// Match ranges in the active document, in order.
    pub matches: Vec<Range<usize>>,
    /// Index of the match the selection was last moved to.
    pub current: Option<usize>,
    pub case_sensitive: bool,
    pub whole_words: bool,
    pub regex: bool,
}

impl FindState {
    pub fn match_count(&self) -> usize {
        self.matches.len()
    }

    /// 1-based position of the current match, for display.
    pub fn current_number(&self) -> Option<usize> {
        self.current.map(|index| index + 1)
    }

    pub fn current_match(&self) -> Option<Range<usize>> {
        self.current
            .and_then(|index| self.matches.get(index))
            .cloned()
    }
}

/// Open the find bar, optionally with the replace row.
pub fn open(cx: &mut App, replace: bool) {
    {
        let workspace = cx.global_mut::<Workspace>();
        let Workspace { editor, find, .. } = workspace;

        if !find.open {
            find.open = true;
            if let Some(document) = editor.active_document() {
                let selected = document.selected_text();
                if !selected.is_empty() && !selected.contains('\n') {
                    find.query = selected.to_string();
                }
            }
        }
        if replace {
            find.replace_visible = true;
        }
        find.focus = FindField::Query;
        find.query_caret = find.query.len();
        refresh(workspace);
    }

    select_current(cx);
    cx.refresh_windows();
}

/// Close the find bar. The query is kept for reopening.
pub fn close(cx: &mut App) {
    let find = &mut cx.global_mut::<Workspace>().find;
    find.open = false;
    find.matches.clear();
    find.current = None;
    cx.refresh_windows();
}

/// Insert typed text at the caret of the focused field.
pub fn type_text(cx: &mut App, text: &str) {
    {
        let workspace = cx.global_mut::<Workspace>();
        let find = &mut workspace.find;
        let (field, caret) = match find.focus {
            FindField::Query => (&mut find.query, &mut find.query_caret),
            FindField::Replace => (&mut find.replacement, &mut find.replace_caret),
        };

        *caret = (*caret).min(field.len());
        field.insert_str(*caret, text);
        *caret += text.len();
        refresh(workspace);
    }

    if cx.global::<Workspace>().find.focus == FindField::Query {
        select_current(cx);
    }
    cx.refresh_windows();
}

/// Remove the character before the caret of the focused field.
pub fn backspace(cx: &mut App) {
    {
        let workspace = cx.global_mut::<Workspace>();
        let find = &mut workspace.find;
        let (field, caret) = match find.focus {
            FindField::Query => (&mut find.query, &mut find.query_caret),
            FindField::Replace => (&mut find.replacement, &mut find.replace_caret),
        };

        *caret = (*caret).min(field.len());
        if *caret > 0 {
            let start = prev_boundary(field, *caret);
            field.replace_range(start..*caret, "");
            *caret = start;
        }
        refresh(workspace);
    }

    if cx.global::<Workspace>().find.focus == FindField::Query {
        select_current(cx);
    }
    cx.refresh_windows();
}

/// Move the caret of the focused field by one character.
pub fn move_caret(cx: &mut App, forward: bool) {
    let find = &mut cx.global_mut::<Workspace>().find;
    let (field, caret) = match find.focus {
        FindField::Query => (&find.query, &mut find.query_caret),
        FindField::Replace => (&find.replacement, &mut find.replace_caret),
    };

    *caret = (*caret).min(field.len());
    *caret = if forward {
        next_boundary(field, *caret)
    } else {
        prev_boundary(field, *caret)
    };
    cx.refresh_windows();
}

/// Move the caret to the start or end of the focused field.
pub fn caret_to_edge(cx: &mut App, end: bool) {
    let find = &mut cx.global_mut::<Workspace>().find;
    let (field, caret) = match find.focus {
        FindField::Query => (&find.query, &mut find.query_caret),
        FindField::Replace => (&find.replacement, &mut find.replace_caret),
    };

    *caret = if end { field.len() } else { 0 };
    cx.refresh_windows();
}

/// Delete the character after the caret of the focused field.
pub fn delete_forward(cx: &mut App) {
    {
        let workspace = cx.global_mut::<Workspace>();
        let find = &mut workspace.find;
        let (field, caret) = match find.focus {
            FindField::Query => (&mut find.query, &mut find.query_caret),
            FindField::Replace => (&mut find.replacement, &mut find.replace_caret),
        };

        *caret = (*caret).min(field.len());
        if *caret < field.len() {
            let end = next_boundary(field, *caret);
            field.replace_range(*caret..end, "");
        }
        refresh(workspace);
    }
}

pub fn next(cx: &mut App) {
    advance(cx, 1);
}

pub fn previous(cx: &mut App) {
    advance(cx, -1);
}

fn advance(cx: &mut App, step: isize) {
    {
        let find = &mut cx.global_mut::<Workspace>().find;
        let count = find.matches.len();
        if count == 0 {
            return;
        }
        let current = find.current.unwrap_or(0) as isize;
        find.current = Some((current + step).rem_euclid(count as isize) as usize);
    }

    select_current(cx);
    cx.refresh_windows();
}

pub fn toggle_case_sensitive(cx: &mut App) {
    {
        let workspace = cx.global_mut::<Workspace>();
        workspace.find.case_sensitive ^= true;
        refresh(workspace);
    }
    select_current(cx);
    cx.refresh_windows();
}

pub fn toggle_whole_words(cx: &mut App) {
    {
        let workspace = cx.global_mut::<Workspace>();
        workspace.find.whole_words ^= true;
        refresh(workspace);
    }
    select_current(cx);
    cx.refresh_windows();
}

pub fn toggle_regex(cx: &mut App) {
    {
        let workspace = cx.global_mut::<Workspace>();
        workspace.find.regex ^= true;
        refresh(workspace);
    }
    select_current(cx);
    cx.refresh_windows();
}

pub fn toggle_replace(cx: &mut App) {
    let find = &mut cx.global_mut::<Workspace>().find;
    find.replace_visible ^= true;
    if !find.replace_visible {
        find.focus = FindField::Query;
    }
    cx.refresh_windows();
}

/// Focus a specific find field.
pub fn focus_field(cx: &mut App, field: FindField) {
    let find = &mut cx.global_mut::<Workspace>().find;
    find.focus = field;
    match field {
        FindField::Query => find.query_caret = find.query.len(),
        FindField::Replace => find.replace_caret = find.replacement.len(),
    }
    cx.refresh_windows();
}

/// Switch between the query and replace fields.
pub fn switch_field(cx: &mut App) {
    let find = &mut cx.global_mut::<Workspace>().find;
    find.focus = match find.focus {
        FindField::Query if find.replace_visible => FindField::Replace,
        _ => FindField::Query,
    };
    match find.focus {
        FindField::Query => find.query_caret = find.query.len(),
        FindField::Replace => find.replace_caret = find.replacement.len(),
    }
    cx.refresh_windows();
}

/// Replace the current match and move to the next one.
pub fn replace_current(cx: &mut App) {
    let (range, replacement) = {
        let workspace = cx.global::<Workspace>();
        let Some(range) = workspace.find.current_match() else {
            return;
        };
        (range, workspace.find.replacement.clone())
    };

    if let Some(document) = cx.global_mut::<Workspace>().editor.active_document_mut() {
        document.replace_range(
            Offset::new(range.start)..Offset::new(range.end),
            &replacement,
        );
    }
    lsp::document_edited(cx);

    {
        let workspace = cx.global_mut::<Workspace>();
        refresh(workspace);
    }
    select_current(cx);
    cx.refresh_windows();
}

/// Replace every match, from the end so earlier ranges stay valid.
pub fn replace_all(cx: &mut App) {
    let (matches, replacement) = {
        let workspace = cx.global::<Workspace>();
        (
            workspace.find.matches.clone(),
            workspace.find.replacement.clone(),
        )
    };
    if matches.is_empty() {
        return;
    }

    if let Some(document) = cx.global_mut::<Workspace>().editor.active_document_mut() {
        for range in matches.into_iter().rev() {
            document.replace_range(
                Offset::new(range.start)..Offset::new(range.end),
                &replacement,
            );
        }
    }
    lsp::document_edited(cx);

    {
        let workspace = cx.global_mut::<Workspace>();
        refresh(workspace);
    }
    cx.refresh_windows();
}

/// Recompute matches after the document changed, without moving the selection.
pub fn refresh_after_edit(cx: &mut App) {
    if !cx.global::<Workspace>().find.open {
        return;
    }
    refresh(cx.global_mut::<Workspace>());
    cx.refresh_windows();
}

/// Search the document with the current find options.
fn compute_matches(document: &ferroide_editor::Document, find: &FindState) -> Vec<Range<usize>> {
    if find.query.is_empty() {
        return Vec::new();
    }

    if find.regex {
        let Ok(regex) = regex::RegexBuilder::new(&find.query)
            .case_insensitive(!find.case_sensitive)
            .build()
        else {
            return Vec::new();
        };
        return regex
            .find_iter(document.text())
            .map(|found| found.range())
            .collect();
    }

    let mut matches = document.find_all(&find.query, find.case_sensitive);
    if find.whole_words {
        matches.retain(|range| is_whole_word(document.text(), range));
    }
    matches
}

fn is_whole_word(text: &str, range: &Range<usize>) -> bool {
    let is_word = |character: Option<char>| {
        character.is_some_and(|character| character.is_alphanumeric() || character == '_')
    };

    !is_word(text[..range.start].chars().next_back()) && !is_word(text[range.end..].chars().next())
}

/// Recompute matches and move the current one to the match at the caret.
fn refresh(workspace: &mut Workspace) {
    let Workspace { editor, find, .. } = workspace;

    let Some(document) = editor.active_document() else {
        find.matches.clear();
        find.current = None;
        return;
    };

    find.matches = compute_matches(document, find);

    if find.matches.is_empty() {
        find.current = None;
    } else {
        let caret = document.selection().range().start;
        let index = find.matches.partition_point(|range| range.end <= caret);
        find.current = Some(index.min(find.matches.len() - 1));
    }
}

/// Move the selection to the current match and reveal it.
fn select_current(cx: &mut App) {
    let workspace = cx.global_mut::<Workspace>();
    let Some(range) = workspace.find.current_match() else {
        return;
    };

    if let Some(document) = workspace.editor.active_document_mut() {
        document.set_selection(Selection::new(
            Offset::new(range.start),
            Offset::new(range.end),
        ));
    }
    workspace.scroll_to_caret.set(true);
}

fn prev_boundary(text: &str, at: usize) -> usize {
    text[..at.min(text.len())]
        .char_indices()
        .next_back()
        .map(|(index, _)| index)
        .unwrap_or(0)
}

fn next_boundary(text: &str, at: usize) -> usize {
    let at = at.min(text.len());
    text[at..]
        .chars()
        .next()
        .map(|character| at + character.len_utf8())
        .unwrap_or(text.len())
}
