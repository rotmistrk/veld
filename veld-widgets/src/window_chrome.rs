//! WindowChrome — draws a titled border around group children.

use veld_core::drawable::Drawable;
use veld_core::event::HandleResult;
use veld_core::geometry::{Point, Size};
use veld_core::group_chrome::{ChildSlot, GroupChrome};
use veld_core::style::{GlyphId, StyleId};

/// A GroupChrome that draws a single-line border with an optional title.
pub struct WindowChrome {
    title: String,
    glyph_id: GlyphId,
    style_id: StyleId,
    focused_style_id: StyleId,
}

impl WindowChrome {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            glyph_id: GlyphId::BORDER_WINDOW,
            style_id: StyleId::BORDER,
            focused_style_id: StyleId::BORDER_FOCUSED,
        }
    }

    pub fn with_glyph(mut self, glyph_id: GlyphId) -> Self {
        self.glyph_id = glyph_id;
        self
    }

    pub fn with_style(mut self, style_id: StyleId) -> Self {
        self.style_id = style_id;
        self
    }

    pub fn with_focused_style(mut self, style_id: StyleId) -> Self {
        self.focused_style_id = style_id;
        self
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn set_title(&mut self, title: &str) {
        self.title = title.to_string();
    }
}

impl GroupChrome for WindowChrome {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _slots: &[ChildSlot], _focused_idx: usize) {
        let w = size.w();
        let h = size.h();
        if w < 2 || h < 2 {
            return;
        }
        buf.set_style(self.style_id);
        buf.hline(0, 1, w as i16 - 2, self.glyph_id);
        buf.hline(h as i16 - 1, 1, w as i16 - 2, self.glyph_id);
        buf.vline(0, 1, h as i16 - 2, self.glyph_id);
        buf.vline(w as i16 - 1, 1, h as i16 - 2, self.glyph_id);
        buf.put_glyph(Point::new(0, 0), self.glyph_id);
        buf.put_glyph(Point::new(w - 1, 0), self.glyph_id);
        buf.put_glyph(Point::new(0, h - 1), self.glyph_id);
        buf.put_glyph(Point::new(w - 1, h - 1), self.glyph_id);
        if !self.title.is_empty() {
            let max_title = (w as usize).saturating_sub(4);
            let display: String = self.title.chars().take(max_title).collect();
            let header = format!(" {} ", display);
            buf.print(Point::new(1, 0), &header);
        }
    }

    fn handle_event(&mut self, _event: &veld_core::event::Event) -> HandleResult {
        HandleResult::Ignored
    }
}
