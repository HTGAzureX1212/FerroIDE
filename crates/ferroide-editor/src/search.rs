//! Text search shared by the editor's find/replace and future project search.
//!
//! Matching is literal by default; the `regex` option switches to the
//! `regex` crate's syntax.

use std::ops::Range;

/// Options for one search.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SearchOptions {
    /// Match case exactly.
    pub case_sensitive: bool,
    /// Only match whole words (letters, digits, and `_`).
    pub whole_words: bool,
    /// Treat the query as a regular expression.
    pub regex: bool,
}

impl SearchOptions {
    pub const fn new() -> Self {
        Self {
            case_sensitive: false,
            whole_words: false,
            regex: false,
        }
    }

    pub const fn case_sensitive(mut self, yes: bool) -> Self {
        self.case_sensitive = yes;
        self
    }

    pub const fn whole_words(mut self, yes: bool) -> Self {
        self.whole_words = yes;
        self
    }

    pub const fn regex(mut self, yes: bool) -> Self {
        self.regex = yes;
        self
    }
}

/// All non-overlapping matches of `query` in `text`, in order.
///
/// Returns an empty list for an empty query or an invalid regex.
pub fn find_all(text: &str, query: &str, options: &SearchOptions) -> Vec<Range<usize>> {
    if query.is_empty() {
        return Vec::new();
    }

    if options.regex {
        let Ok(regex) = regex::RegexBuilder::new(query)
            .case_insensitive(!options.case_sensitive)
            .build()
        else {
            return Vec::new();
        };
        return regex.find_iter(text).map(|found| found.range()).collect();
    }

    let mut matches = Vec::new();
    let mut at = 0;

    while at < text.len() {
        if let Some(end) = match_at(text, at, query, options.case_sensitive) {
            let range = at..end;
            if !options.whole_words || is_whole_word(text, &range) {
                matches.push(range);
            }
            at = end;
        } else {
            at = next_boundary(text, at);
        }
    }

    matches
}

/// Match `query` at `at`, returning the end offset.
///
/// Case folding is ASCII-only, which covers code identifiers and keywords
/// without risking byte offsets from Unicode case mappings.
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

/// Whether a match is bounded by non-word characters on both sides.
fn is_whole_word(text: &str, range: &Range<usize>) -> bool {
    let is_word = |character: Option<char>| {
        character.is_some_and(|character| character.is_alphanumeric() || character == '_')
    };

    !is_word(text[..range.start].chars().next_back()) && !is_word(text[range.end..].chars().next())
}

/// The previous character boundary before `at`.
pub fn prev_boundary(text: &str, at: usize) -> usize {
    text[..at.min(text.len())]
        .char_indices()
        .next_back()
        .map(|(index, _)| index)
        .unwrap_or(0)
}

/// The next character boundary after `at`.
pub fn next_boundary(text: &str, at: usize) -> usize {
    let at = at.min(text.len());
    text[at..]
        .chars()
        .next()
        .map(|character| at + character.len_utf8())
        .unwrap_or(text.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal_matches_are_non_overlapping() {
        assert_eq!(
            find_all(
                "aaa aa aaaa",
                "aa",
                &SearchOptions::new().case_sensitive(true)
            ),
            vec![0..2, 4..6, 7..9, 9..11]
        );
        assert!(find_all("aaa", "", &SearchOptions::new()).is_empty());
    }

    #[test]
    fn case_sensitive_and_insensitive() {
        let text = "Foo foo FOO";
        assert_eq!(
            find_all(text, "foo", &SearchOptions::new()),
            vec![0..3, 4..7, 8..11]
        );
        assert_eq!(
            find_all(text, "foo", &SearchOptions::new().case_sensitive(true)),
            vec![4..7]
        );
    }

    #[test]
    fn whole_words_ignore_matches_inside_words() {
        let text = "let cat = scatter + cat;";
        assert_eq!(
            find_all(text, "cat", &SearchOptions::new().whole_words(true)),
            vec![4..7, 20..23]
        );
        assert_eq!(
            find_all(
                text,
                "cat",
                &SearchOptions::new().whole_words(true).case_sensitive(true)
            ),
            vec![4..7, 20..23]
        );
    }

    #[test]
    fn regex_matches_and_invalid_patterns() {
        let text = "let x1 = 10; let x2 = 20;";
        assert_eq!(
            find_all(text, r"x(\d)", &SearchOptions::new().regex(true)),
            vec![4..6, 17..19]
        );
        assert!(find_all(text, "(", &SearchOptions::new().regex(true)).is_empty());
    }

    #[test]
    fn boundaries_step_over_whole_characters() {
        let text = "héllo";
        assert_eq!(next_boundary(text, 0), 1);
        assert_eq!(next_boundary(text, 1), 3);
        assert_eq!(prev_boundary(text, 3), 1);
        assert_eq!(prev_boundary(text, 0), 0);
        assert_eq!(next_boundary(text, text.len()), text.len());
    }
}
