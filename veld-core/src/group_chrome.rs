//! GroupChrome trait and ChildSlot — public interface for group decoration.

use crate::drawable::Drawable;
use crate::event::{Event, HandleResult};
use crate::geometry::{Point, Size};
use crate::view::View;

/// Associated data for a child in a group.
pub struct ChildSlot {
    pub(crate) origin: Point,
    pub(crate) z_order: i16,
    pub(crate) child: Box<dyn View>,
}

impl ChildSlot {
    pub fn origin(&self) -> Point {
        self.origin
    }

    pub fn z_order(&self) -> i16 {
        self.z_order
    }
}

/// User implements this for group chrome (non-geometric decoration).
pub trait GroupChrome: Send {
    /// Draw own decoration into buffer (borders drawn by group from layout).
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, slots: &[ChildSlot], focused_idx: usize);

    /// Handle event (chrome-specific, e.g. tab switching keys).
    fn handle_event(&mut self, _event: &Event) -> HandleResult {
        HandleResult::Ignored
    }
}
