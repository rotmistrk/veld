use crate::drawable::Drawable;
use crate::event::{Event, HandleResult};
use crate::geometry::Size;

use super::ChildSlot;

/// User implements this for group chrome (non-geometric decoration).
pub trait GroupChrome: Send {
    /// Draw own decoration into buffer (borders drawn by group from layout).
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, slots: &[ChildSlot], focused_idx: usize);

    /// Handle event (chrome-specific, e.g. tab switching keys).
    fn handle_event(&mut self, _event: &Event) -> HandleResult {
        HandleResult::Ignored
    }
}

/// No-op chrome (no decoration). Useful for tests and wrapper groups.
impl GroupChrome for () {
    fn draw(&mut self, _buf: &mut dyn Drawable, _size: Size, _slots: &[ChildSlot], _focused_idx: usize) {}
}
