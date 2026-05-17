use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;
use veld_core::style::StyleId;

use super::InputLine;

impl LeafContent for InputLine {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _focused: bool) {
        let w = size.w() as usize;
        self.ensure_cursor_visible(w);
        if let Some(echo) = self.echo_char {
            let count = self.text[self.scroll_offset..].chars().take(w).count();
            buf.print(Point::new(0, 0), &echo.to_string().repeat(count));
            return;
        }
        let visible = self.visible_text(w);
        if let Some((ss, se)) = self.sel_range() {
            let vs = self.scroll_offset;
            let hs = ss.max(vs).saturating_sub(vs);
            let he = se.min(vs + visible.len()).saturating_sub(vs);
            if hs < he && hs < visible.len() {
                buf.set_style(StyleId::DEFAULT);
                buf.print(Point::new(0, 0), &visible[..hs]);
                buf.set_style(StyleId::SELECTION);
                buf.print(Point::new(hs as u16, 0), &visible[hs..he]);
                buf.set_style(StyleId::DEFAULT);
                buf.print(Point::new(he as u16, 0), &visible[he..]);
                return;
            }
        }
        buf.print(Point::new(0, 0), &visible);
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        match event {
            Event::Key(key) => self.handle_key(key),
            _ => HandleResult::Ignored,
        }
    }

    fn size_hint(&self) -> SizeHint {
        let w = self.text.chars().count().max(20) as u16;
        SizeHint::new(
            Size::new(1, 1),
            Size::new(w, 1),
            Some(Size::new(u16::MAX, 1)),
            Stretch::new(1, 0),
        )
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::focusable()
    }
}
