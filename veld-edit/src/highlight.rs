//! Highlight — syntax highlighting abstraction.
//!
//! Design (proven in kairn):
//! - Viewport-only: never highlight the whole file, only visible lines
//! - State caching: parse state snapshots every N lines for fast seek
//! - Surgical invalidation: edit at line N discards state from N forward
//! - Synchronous: terminal viewports are small (~40 lines), no async needed
//! - Overlay model: syntax is base layer; search/brackets/selection overlay on top

use crate::buffer::TextBuffer;
use veld_core::style::StyleId;

/// A highlighted span within a line (byte offsets).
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

/// Incremental syntax highlighter with state caching.
///
/// Implementations (syntect, tree-sitter, custom) manage their own
/// parse state cache internally. The contract:
///
/// 1. `highlight_range` is called each frame with the visible viewport.
///    It must be fast (~1ms for 50 lines). Use cached parse states.
/// 2. `invalidate_from(line)` is called on every edit. Discard cached
///    state from that line forward. Everything before is still valid.
/// 3. `invalidate_all()` on theme change or file reload.
pub trait Highlighter: Send {
    /// Highlight lines [start_line, end_line) for the visible viewport.
    /// Returns one Vec<HighlightSpan> per line, in order.
    /// The buffer is provided for reading line content.
    fn highlight_range(&mut self, buffer: &TextBuffer, start_line: usize, end_line: usize) -> Vec<Vec<HighlightSpan>>;

    /// Invalidate cached parse state from line N forward.
    /// Called on every buffer edit at or before line N.
    fn invalidate_from(&mut self, line: usize);

    /// Full invalidation (theme change, file reload, language change).
    fn invalidate_all(&mut self);
}
