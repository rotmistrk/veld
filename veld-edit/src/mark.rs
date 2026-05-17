//! Marks — named positions that survive edits.

/// Unique identifier for a mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MarkId(pub u64);

/// Determines which direction a mark sticks to when text is inserted at its position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gravity {
    /// Mark stays to the left of inserted text.
    Left,
    /// Mark stays to the right of inserted text.
    Right,
}

/// A named position in the buffer that adjusts with edits.
#[derive(Clone, Debug)]
pub struct Mark {
    id: MarkId,
    line: usize,
    col: usize,
    gravity: Gravity,
}

impl Mark {
    /// Create a new mark.
    pub fn new(id: MarkId, line: usize, col: usize, gravity: Gravity) -> Self {
        Self { id, line, col, gravity }
    }

    pub fn id(&self) -> MarkId {
        self.id
    }

    pub fn line(&self) -> usize {
        self.line
    }

    pub fn col(&self) -> usize {
        self.col
    }

    pub fn gravity(&self) -> Gravity {
        self.gravity
    }

    /// Update the mark's position.
    pub fn set_position(&mut self, line: usize, col: usize) {
        self.line = line;
        self.col = col;
    }
}
