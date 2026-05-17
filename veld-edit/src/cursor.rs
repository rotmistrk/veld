//! Cursor — position in the text buffer.

/// A single cursor position.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cursor {
    line: usize,
    col: usize,
}

impl Cursor {
    pub fn new(line: usize, col: usize) -> Self {
        Self { line, col }
    }

    pub fn line(&self) -> usize {
        self.line
    }

    pub fn col(&self) -> usize {
        self.col
    }

    pub fn set_line(&mut self, line: usize) {
        self.line = line;
    }

    pub fn set_col(&mut self, col: usize) {
        self.col = col;
    }
}
