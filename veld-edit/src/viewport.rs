//! Viewport — per-view scroll and display state.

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

    /// Adjust scroll so the given line is visible.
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

    /// Return the range of visible lines as (first, last) inclusive.
    pub fn visible_line_range(&self) -> (usize, usize) {
        let last = self.scroll_line + (self.height as usize).saturating_sub(1);
        (self.scroll_line, last)
    }
}
