//! StatusBarChrome — horizontal group chrome with no border, just background fill.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult};
use veld_core::geometry::Size;
use veld_core::group_chrome::{ChildSlot, GroupChrome};
use veld_core::style::StyleId;

/// A GroupChrome that fills the entire area with a background style. No border.
pub struct StatusBarChrome {
    style: StyleId,
}

impl StatusBarChrome {
    pub fn new(style: StyleId) -> Self {
        Self { style }
    }

    pub fn style(&self) -> StyleId {
        self.style
    }
}

impl GroupChrome for StatusBarChrome {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _slots: &[ChildSlot], _focused_idx: usize) {
        buf.set_style(self.style);
        buf.fill_rect(0, 0, size.w(), size.h(), ' ');
    }

    fn handle_event(&mut self, _event: &Event) -> HandleResult {
        HandleResult::Ignored
    }
}
