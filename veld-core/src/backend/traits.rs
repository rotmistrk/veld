use std::time::Duration;

use crate::compositable::Compositable;
use crate::event::Event;
use crate::theme::Theme;

use super::{Clipboard, DisplayInfo};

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
    /// Get a waker handle for background threads to signal the event loop.
    /// Returns None if the backend doesn't support wake (e.g., test backends).
    fn waker(&self) -> Option<std::sync::Arc<dyn crate::waker::Waker>> {
        None
    }
}
