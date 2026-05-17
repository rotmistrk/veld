//! Viewport — per-view scroll and display state (wrap-aware).

use crate::wrap::WrapLayout;

/// Per-view scroll position and dimensions.
pub struct Viewport {
    scroll_line: usize,
    scroll_col: usize,
    height: u16,
    width: u16,
}

impl Viewport {
    /// Create a new viewport with the given dimensions.
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            scroll_line: 0,
            scroll_col: 0,
            height,
            width,
        }
    }

    /// Current vertical scroll offset (first visible line).
    pub fn scroll_line(&self) -> usize {
        self.scroll_line
    }

    /// Current horizontal scroll offset.
    pub fn scroll_col(&self) -> usize {
        self.scroll_col
    }

    /// Viewport height in rows.
    pub fn height(&self) -> u16 {
        self.height
    }

    /// Viewport width in columns.
    pub fn width(&self) -> u16 {
        self.width
    }

    /// Set the scroll position.
    pub fn set_scroll(&mut self, line: usize, col: usize) {
        self.scroll_line = line;
        self.scroll_col = col;
    }

    /// Update viewport dimensions.
    pub fn set_size(&mut self, width: u16, height: u16) {
        self.width = width;
        self.height = height;
    }

    /// Adjust scroll so the given line is visible (non-wrap mode).
    pub fn ensure_visible(&mut self, line: usize) {
        if line < self.scroll_line {
            self.scroll_line = line;
        } else {
            let h = self.height as usize;
            if h > 0 && line >= self.scroll_line + h {
                self.scroll_line = line - h + 1;
            }
        }
    }

    /// Return the range of visible lines as (first, last) inclusive (non-wrap).
    pub fn visible_line_range_simple(&self) -> (usize, usize) {
        let last = self.scroll_line + (self.height as usize).saturating_sub(1);
        (self.scroll_line, last)
    }

    /// Adjust scroll so the cursor's physical row is visible, accounting for wrap.
    pub fn ensure_cursor_visible(&mut self, cursor_line: usize, cursor_col: usize, wrap: &dyn WrapLayout) {
        let h = self.height as usize;
        if h == 0 {
            return;
        }
        let (cursor_row, _) = wrap.logical_to_physical(cursor_line, cursor_col);
        let scroll_row = wrap.first_row_of_line(self.scroll_line);

        if cursor_row < scroll_row {
            // Scroll up: find the logical line that contains cursor_row.
            self.scroll_line = wrap.physical_to_logical(cursor_row, 0).0;
        } else if cursor_row >= scroll_row + h {
            // Scroll down: we need cursor_row to be within the visible area.
            // Find the line whose first row makes cursor_row fit in viewport.
            let target_top_row = cursor_row - h + 1;
            let mut line = wrap.physical_to_logical(target_top_row, 0).0;
            // If this line starts before target_top_row, advance to next line
            // so the viewport actually starts at or after target_top_row.
            if wrap.first_row_of_line(line) < target_top_row {
                line += 1;
            }
            self.scroll_line = line;
        }
    }

    /// First and last visible logical lines, accounting for wrapping.
    pub fn visible_line_range(&self, wrap: &dyn WrapLayout) -> (usize, usize) {
        let h = self.height as usize;
        if h == 0 {
            return (self.scroll_line, self.scroll_line);
        }
        let first = self.scroll_line;
        let start_row = wrap.first_row_of_line(first);
        let end_row = start_row + h - 1;
        let (last_line, _) = wrap.physical_to_logical(end_row, 0);
        (first, last_line)
    }

    /// Physical row of cursor relative to viewport top (for rendering).
    pub fn cursor_physical_row(&self, cursor_line: usize, cursor_col: usize, wrap: &dyn WrapLayout) -> usize {
        let (cursor_row, _) = wrap.logical_to_physical(cursor_line, cursor_col);
        let scroll_row = wrap.first_row_of_line(self.scroll_line);
        cursor_row.saturating_sub(scroll_row)
    }
}
