//! Backend trait and display abstractions — lives in core so all backend
//! crates (terminal, X11, Aqua, iOS) implement the same interface.

use std::time::Duration;

use crate::compositable::Compositable;
use crate::event::Event;
use crate::geometry::Size;
use crate::theme::Theme;

/// Physical pixel dimensions of a single text cell (monospaced font).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellMetrics {
    pub width_px: u16,
    pub height_px: u16,
}

impl Default for CellMetrics {
    fn default() -> Self {
        // Terminal fallback: 1:1 (no pixel info available).
        Self {
            width_px: 1,
            height_px: 1,
        }
    }
}

/// Display information provided by the backend.
#[derive(Clone, Copy, Debug)]
pub struct DisplayInfo {
    /// Window/terminal size in cells.
    pub cells: Size,
    /// Pixel dimensions of one cell.
    pub cell_metrics: CellMetrics,
    /// Logical DPI (96 = standard, 192 = retina/HiDPI).
    pub dpi: u16,
}

/// Backend trait — abstraction over terminal, X11, Aqua, iOS.
///
/// All coordinates in the public API are in cells. The backend is responsible
/// for cell↔pixel mapping internally.
pub trait Backend: Send {
    /// Enter application mode (raw mode / create window).
    fn enter(&mut self);
    /// Leave application mode (restore terminal / destroy window).
    fn leave(&mut self);
    /// Current display info (size, cell metrics, DPI).
    fn display_info(&self) -> DisplayInfo;
    /// Flush rendered output to display. Backend resolves StyleId → colors via theme.
    fn flush(&mut self, output: &dyn Compositable, theme: &dyn Theme);
    /// Poll for next event with timeout. None = timeout expired.
    fn poll_event(&mut self, timeout: Duration) -> Option<Event>;
    /// Force full redraw on next flush.
    fn invalidate(&mut self);
    /// Whether this backend supports inline graphics rendering.
    fn supports_graphics(&self) -> bool {
        false
    }
    /// Detect system color mode (dark/light). None = unknown.
    fn color_mode(&self) -> Option<crate::theme::ColorMode> {
        None
    }
    /// Access to system clipboard. None if unavailable.
    fn clipboard(&self) -> Option<&dyn Clipboard> {
        None
    }
}

/// System clipboard abstraction.
///
/// Implementations:
/// - Terminal: OSC 52 (works through tmux/ssh/screen)
/// - X11: CLIPBOARD/PRIMARY selections
/// - Aqua: NSPasteboard
/// - iOS: UIPasteboard
pub trait Clipboard: Send + Sync {
    /// Get clipboard contents. None if empty or unavailable.
    fn get(&self) -> Option<String>;
    /// Set clipboard contents.
    fn set(&self, content: &str);
}
