//! Interned language handles.

/// A language registered in a [`crate::LanguageRegistry`].
///
/// Opaque and cheap to copy. Index 0 is always Plain Text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LanguageId(u16);

impl LanguageId {
    /// The fallback for files no language claims.
    pub const PLAIN_TEXT: Self = Self(0);

    pub const fn from_index(index: u16) -> Self {
        Self(index)
    }

    pub const fn index(self) -> u16 {
        self.0
    }
}
