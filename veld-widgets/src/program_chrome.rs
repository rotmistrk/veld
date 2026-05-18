//! ProgramChrome — top-level application chrome (minimal bg fill).

use veld_core::drawable::Drawable;
use veld_core::geometry::Size;
use veld_core::group_chrome::{ChildSlot, GroupChrome};
use veld_core::style::StyleId;

/// Minimal chrome for the top-level Program group.
/// Fills background; no borders or decoration.
pub struct ProgramChrome {
    bg_style: StyleId,
}

impl ProgramChrome {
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

impl Default for ProgramChrome {
    fn default() -> Self {
        Self::new()
    }
}

impl GroupChrome for ProgramChrome {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _slots: &[ChildSlot], _focused_idx: usize) {
        buf.set_style(self.bg_style);
        buf.fill_rect(0, 0, size.w(), size.h(), ' ');
    }
}
