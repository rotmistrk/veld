//! DesktopChrome — draws separators between panels.
//!
//! Separator lines come from the layout's LineSegment declarations.
//! Currently minimal — GroupCore will be enhanced to draw line segments
//! from LayoutResult automatically. DesktopChrome adds no extra decoration.

use veld_core::drawable::Drawable;
use veld_core::geometry::Size;
use veld_core::group_chrome::{ChildSlot, GroupChrome};
use veld_core::style::StyleId;

/// Chrome for the desktop area. Draws background; separators come from layout.
pub struct DesktopChrome {
    bg_style: StyleId,
}

impl DesktopChrome {
    pub fn new() -> Self {
        Self {
            bg_style: StyleId::DEFAULT,
        }
    }

    pub fn with_style(mut self, style: StyleId) -> Self {
        self.bg_style = style;
        self
    }
}

impl Default for DesktopChrome {
    fn default() -> Self {
        Self::new()
    }
}

impl GroupChrome for DesktopChrome {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _slots: &[ChildSlot], _focused_idx: usize) {
        buf.set_style(self.bg_style);
        buf.fill_rect(0, 0, size.w(), size.h(), ' ');
    }
}
