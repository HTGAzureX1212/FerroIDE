//! A selection is an anchor and a head.
//!
//! The head is the cursor. `anchor == head` is a caret. The anchor stays put
//! while the head moves, so selections keep their direction.

use std::ops::Range;

use crate::Offset;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    pub anchor: Offset,
    pub head: Offset,
}

impl Selection {
    pub const fn caret(at: Offset) -> Self {
        Self {
            anchor: at,
            head: at,
        }
    }

    pub const fn new(anchor: Offset, head: Offset) -> Self {
        Self { anchor, head }
    }

    /// The selected range, independent of direction.
    pub fn range(self) -> Range<usize> {
        let (start, end) = if self.anchor <= self.head {
            (self.anchor.get(), self.head.get())
        } else {
            (self.head.get(), self.anchor.get())
        };
        start..end
    }

    pub fn is_caret(self) -> bool {
        self.anchor == self.head
    }

    pub fn is_reversed(self) -> bool {
        self.anchor > self.head
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_is_normalized_and_direction_is_preserved() {
        let forward = Selection::new(Offset::new(2), Offset::new(7));
        assert_eq!(forward.range(), 2..7);
        assert!(!forward.is_reversed());

        let backward = Selection::new(Offset::new(7), Offset::new(2));
        assert_eq!(backward.range(), 2..7);
        assert!(backward.is_reversed());

        assert!(Selection::caret(Offset::new(3)).is_caret());
    }
}
