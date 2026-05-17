//! Highlight — syntax highlighting abstraction.

use veld_core::style::StyleId;

/// A highlighted span within a line.
#[derive(Clone, Copy, Debug)]
pub struct HighlightSpan {
    start: usize,
    end: usize,
    style: StyleId,
}

impl HighlightSpan {
    pub fn new(start: usize, end: usize, style: StyleId) -> Self {
        Self { start, end, style }
    }

    pub fn start(&self) -> usize {
        self.start
    }

    pub fn end(&self) -> usize {
        self.end
    }

    pub fn style(&self) -> StyleId {
        self.style
    }
}

/// Syntax highlighter. Pluggable — syntect, tree-sitter, or custom.
pub trait Highlighter: Send {
    /// Highlight a single line. Returns spans sorted by start.
    fn highlight_line(&mut self, line_idx: usize, line: &str) -> Vec<HighlightSpan>;
    /// Notify that lines changed (for incremental parsers).
    fn invalidate(&mut self, from_line: usize);
}
