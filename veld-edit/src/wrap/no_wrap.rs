//! NoWrapLayout — trivial 1:1 mapping (no wrapping).

use super::traits::WrapLayout;

/// Layout with no wrapping: each logical line is one physical row.
pub struct NoWrapLayout {
    line_count: usize,
}

impl NoWrapLayout {
    /// Create a new no-wrap layout for the given number of lines.
    pub fn new(line_count: usize) -> Self {
        Self { line_count }
    }

    /// Update the line count (e.g. after insert/delete).
    pub fn set_line_count(&mut self, n: usize) {
        self.line_count = n;
    }
}

impl WrapLayout for NoWrapLayout {
    fn physical_rows(&self, _line: usize) -> usize {
        1
    }

    fn logical_to_physical(&self, line: usize, col: usize) -> (usize, usize) {
        (line, col)
    }

    fn physical_to_logical(&self, row: usize, col: usize) -> (usize, usize) {
        (row, col)
    }

    fn total_physical_rows(&self) -> usize {
        self.line_count
    }

    fn first_row_of_line(&self, line: usize) -> usize {
        line
    }

    fn invalidate_from(&mut self, _line: usize) {}
}
