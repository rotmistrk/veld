//! LeafContent implementation and draw helpers for TabBar.

use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;
use veld_core::style::{GlyphId, StyleId};

use super::TabBar;
use crate::sat_u16;

impl TabBar {
    fn draw_tab(&self, buf: &mut dyn Drawable, idx: usize, x: &mut u16, num: &mut u16) -> bool {
        let tab = &self.tabs[idx];
        let is_active = idx == self.active;
        buf.set_style(if is_active {
            StyleId::SELECTION
        } else {
            StyleId::DEFAULT
        });
        buf.put_glyph(Point::new(*x, 0), GlyphId::TAB_SEPARATOR);
        *x += 1;
        if *x >= self.width {
            return false;
        }
        if self.show_index && !is_active {
            *num += 1;
            if *num <= 9 {
                let ns = format!("{num}:");
                buf.print(Point::new(*x, 0), &ns);
                *x += sat_u16(ns.len());
            }
        }
        let max_label = (self.width - *x).saturating_sub(3) as usize;
        let label = if tab.label.len() > max_label {
            &tab.label[..max_label]
        } else {
            &tab.label
        };
        buf.print(Point::new(*x, 0), label);
        *x += sat_u16(label.len());
        if tab.dirty {
            buf.print(Point::new(*x, 0), " •");
            *x += 2;
        }
        true
    }

    fn draw_overflow(&self, buf: &mut dyn Drawable, x: u16, order_pos: usize) {
        let hidden = self.order.len() - order_pos - 1;
        if hidden > 0 {
            buf.set_style(StyleId::DEFAULT);
            buf.put_glyph(Point::new(x, 0), GlyphId::TAB_SEPARATOR);
            buf.put_glyph(Point::new(x + 1, 0), GlyphId::DROPDOWN_ARROW);
            let num_str = format!("{hidden}");
            buf.print(Point::new(x + 2, 0), &num_str);
        }
    }
}

impl LeafContent for TabBar {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _focused: bool) {
        self.width = size.w();
        if self.tabs.is_empty() {
            buf.set_style(StyleId::DEFAULT);
            buf.put_glyph(Point::new(0, 0), GlyphId::TAB_SEPARATOR);
            return;
        }
        let mut x: u16 = 0;
        let mut num = 0u16;
        for (pos, &idx) in self.order.iter().enumerate() {
            if !self.draw_tab(buf, idx, &mut x, &mut num) {
                break;
            }
            if x >= self.width.saturating_sub(2) {
                self.draw_overflow(buf, x, pos);
                return;
            }
        }
        buf.set_style(StyleId::DEFAULT);
        buf.put_glyph(Point::new(x, 0), GlyphId::TAB_SEPARATOR);
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        match event {
            Event::Key(key) => self.handle_key(key),
            _ => HandleResult::Ignored,
        }
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::new(
            Size::new(1, 1),
            Size::new(u16::MAX, 1),
            Some(Size::new(u16::MAX, 1)),
            Stretch::new(1, 0),
        )
    }

    fn options(&self) -> ViewOptions {
        ViewOptions::focusable()
    }
}
