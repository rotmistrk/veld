//! WordWrapLayout — wraps at word boundaries.

use super::traits::WrapLayout;
use crate::buffer::TextBuffer;

/// Layout that wraps lines at word boundaries, falling back to char wrap
/// for words longer than the width.
pub struct WordWrapLayout {
    width: u16,
    breaks: Vec<Vec<usize>>,
    row_offsets: Vec<usize>,
}

impl WordWrapLayout {
    /// Create a new word-wrap layout with the given width.
    pub fn new(width: u16) -> Self {
        Self {
            width: width.max(1),
            breaks: Vec::new(),
            row_offsets: vec![0],
        }
    }

    /// Update the wrap width and clear cached state.
    pub fn set_width(&mut self, width: u16) {
        self.width = width.max(1);
        self.breaks.clear();
        self.row_offsets = vec![0];
    }

    /// Recompute layout from the buffer.
    pub fn rebuild(&mut self, buffer: &TextBuffer) {
        let count = buffer.line_count();
        self.breaks.clear();
        self.breaks.reserve(count);
        self.row_offsets.clear();
        self.row_offsets.reserve(count + 1);

        let mut cumulative = 0;
        for i in 0..count {
            self.row_offsets.push(cumulative);
            let line = buffer.line(i).unwrap_or("");
            let line_breaks = Self::compute_breaks(line, self.width as usize);
            cumulative += line_breaks.len() + 1; // segments = breaks + 1
            self.breaks.push(line_breaks);
        }
        self.row_offsets.push(cumulative);
    }

    fn compute_breaks(line: &str, width: usize) -> Vec<usize> {
        if line.is_empty() {
            return Vec::new();
        }

        let mut breaks = Vec::new();
        let mut pos = 0;
        let chars: Vec<char> = line.chars().collect();
        let total = chars.len();

        while pos < total {
            let remaining = total - pos;
            if remaining <= width {
                break;
            }

            // Look for last break opportunity within [pos..pos+width]
            let end = pos + width;
            let mut break_at = None;
            for i in (pos + 1..=end).rev() {
                if i < total && is_break_point(&chars, i) {
                    break_at = Some(i);
                    break;
                }
            }

            let bp = break_at.unwrap_or(end); // fallback: char wrap
            breaks.push(bp);
            pos = bp;
        }

        breaks
    }

    fn physical_rows_for_line(&self, line: usize) -> usize {
        self.breaks.get(line).map_or(1, |b| b.len() + 1)
    }
}

fn is_break_point(chars: &[char], idx: usize) -> bool {
    // Break before this char if the previous char is a space or punctuation
    if idx == 0 {
        return false;
    }
    let prev = chars[idx - 1];
    prev == ' ' || prev == '\t' || prev == '-'
}

impl WrapLayout for WordWrapLayout {
    fn physical_rows(&self, line: usize) -> usize {
        self.physical_rows_for_line(line)
    }

    fn logical_to_physical(&self, line: usize, col: usize) -> (usize, usize) {
        let base_row = self.row_offsets.get(line).copied().unwrap_or(0);
        let breaks = match self.breaks.get(line) {
            Some(b) => b,
            None => return (base_row, col),
        };

        // Find which segment the col falls into
        let mut row_within = 0;
        let mut seg_start = 0;
        for &bp in breaks {
            if col < bp {
                break;
            }
            row_within += 1;
            seg_start = bp;
        }

        (base_row + row_within, col - seg_start)
    }

    fn physical_to_logical(&self, row: usize, col: usize) -> (usize, usize) {
        let line = match self.row_offsets[..self.row_offsets.len().saturating_sub(1)].binary_search(&row) {
            Ok(i) => {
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

        let breaks = match self.breaks.get(line) {
            Some(b) => b,
            None => return (line, col),
        };

        let seg_start = if row_within == 0 {
            0
        } else {
            breaks.get(row_within - 1).copied().unwrap_or(0)
        };

        (line, seg_start + col)
    }

    fn total_physical_rows(&self) -> usize {
        self.row_offsets.last().copied().unwrap_or(0)
    }

    fn first_row_of_line(&self, line: usize) -> usize {
        self.row_offsets.get(line).copied().unwrap_or(0)
    }

    fn invalidate_from(&mut self, line: usize) {
        self.breaks.truncate(line);
        self.row_offsets.truncate(line + 1);
    }
}
