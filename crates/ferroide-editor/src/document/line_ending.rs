//! Line ending detection and conversion.

/// How a file ends its lines.
///
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineEnding {
    #[default]
    Lf,
    Crlf,
}

impl LineEnding {
    pub(crate) fn detect(text: &str) -> Self {
        if text.contains("\r\n") {
            Self::Crlf
        } else {
            Self::Lf
        }
    }

    /// Normalize file text to `\n` for the buffer.
    pub(crate) fn to_lf(self, text: String) -> String {
        match self {
            Self::Lf => text,
            Self::Crlf => text.replace("\r\n", "\n"),
        }
    }

    /// Restore the file's line endings when saving.
    pub(crate) fn to_file_text(self, text: &str) -> String {
        match self {
            Self::Lf => text.to_string(),
            Self::Crlf => text.replace('\n', "\r\n"),
        }
    }
}
