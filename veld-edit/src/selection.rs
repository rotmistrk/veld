//! Selection — a range in the buffer.

use crate::cursor::Cursor;

/// A selection between two cursor positions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection {
    anchor: Cursor,
    head: Cursor,
}

impl Selection {
    pub fn new(anchor: Cursor, head: Cursor) -> Self {
        Self { anchor, head }
    }

    pub fn anchor(&self) -> Cursor {
        self.anchor
    }

    pub fn head(&self) -> Cursor {
        self.head
    }

    pub fn is_empty(&self) -> bool {
        self.anchor == self.head
    }

    /// Normalized: start <= end.
    pub fn start(&self) -> Cursor {
        if (self.anchor.line(), self.anchor.col()) <= (self.head.line(), self.head.col()) {
            self.anchor
        } else {
            self.head
        }
    }

    pub fn end(&self) -> Cursor {
        if (self.anchor.line(), self.anchor.col()) <= (self.head.line(), self.head.col()) {
            self.head
        } else {
            self.anchor
        }
    }
}
