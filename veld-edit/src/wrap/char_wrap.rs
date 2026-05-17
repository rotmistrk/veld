//! CharWrapLayout — wraps at exact column width.

use super::traits::WrapLayout;
use crate::buffer::TextBuffer;

/// Layout that wraps lines at exact character-column boundaries.
pub struct CharWrapLayout {
    width: u16,
    line_lengths: Vec<usize>,
    row_offsets: Vec<usize>,
}

impl CharWrapLayout {
    /// Create a new char-wrap layout with the given width.
    pub fn new(width: u16) -> Self {
        Self {
            width: width.max(1),
            line_lengths: Vec::new(),
            row_offsets: vec![0],
        }
    }

    /// Update the wrap width and clear cached state.
    pub fn set_width(&mut self, width: u16) {
        self.width = width.max(1);
        self.line_lengths.clear();
        self.row_offsets = vec![0];
    }

    /// Recompute layout from the buffer.
    pub fn rebuild(&mut self, buffer: &TextBuffer) {
        let count = buffer.line_count();
        self.line_lengths.clear();
        self.line_lengths.reserve(count);
        self.row_offsets.clear();
        self.row_offsets.reserve(count + 1);

        let mut cumulative = 0;
        for i in 0..count {
            self.row_offsets.push(cumulative);
            let len = buffer.line_len(i);
            self.line_lengths.push(len);
            cumulative += self.rows_for_length(len);
        }
        self.row_offsets.push(cumulative);
    }

    fn rows_for_length(&self, char_len: usize) -> usize {
        if char_len == 0 {
            1
        } else {
            char_len.div_ceil(self.width as usize)
        }
    }
}

impl WrapLayout for CharWrapLayout {
    fn physical_rows(&self, line: usize) -> usize {
        self.rows_for_length(self.line_lengths.get(line).copied().unwrap_or(0))
    }

    fn logical_to_physical(&self, line: usize, col: usize) -> (usize, usize) {
        let base_row = self.row_offsets.get(line).copied().unwrap_or(0);
        let w = self.width as usize;
        let row_within = col / w;
        let col_within = col % w;
        (base_row + row_within, col_within)
    }

    fn physical_to_logical(&self, row: usize, col: usize) -> (usize, usize) {
        let line = match self.row_offsets[..self.row_offsets.len().saturating_sub(1)].binary_search(&row) {
            Ok(i) => {
                // Exact match — but multiple lines can start at the same row offset
                // if the previous line had exactly the right number of rows.
                // Find the last line whose offset equals `row`.
                let mut idx = i;
                while idx + 1 < self.row_offsets.len().saturating_sub(1) && self.row_offsets[idx + 1] == row {
                    idx += 1;
                }
                idx
            }
            Err(i) => i.saturating_sub(1),
        };
        let base_row = self.row_offsets.get(line).copied().unwrap_or(0);
        let row_within = row - base_row;
        let w = self.width as usize;
        let logical_col = row_within * w + col;
        (line, logical_col)
    }

    fn total_physical_rows(&self) -> usize {
        self.row_offsets.last().copied().unwrap_or(0)
    }

    fn first_row_of_line(&self, line: usize) -> usize {
        self.row_offsets.get(line).copied().unwrap_or(0)
    }

    fn invalidate_from(&mut self, line: usize) {
        self.line_lengths.truncate(line);
        self.row_offsets.truncate(line + 1);
    }
}
