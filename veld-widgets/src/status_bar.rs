//! StatusBar — LeafContent that composes status items.
//!
//! Items are arranged left/right by gravity. One item at a time may be
//! modal (exclusive — takes over the full bar width for input).

use veld_core::compositable::{Fit, Graphic};
use veld_core::drawable::Drawable;
use veld_core::event::{Event, HandleResult, ViewOptions};
use veld_core::geometry::{Point, Size};
use veld_core::layout::{SizeHint, Stretch};
use veld_core::leaf::LeafContent;
use veld_core::style::{GlyphId, StyleId};

use crate::gravity::Gravity;
use crate::status_item_content::StatusItemContent;

struct ItemSlot {
    item: Box<dyn StatusItemContent>,
    gravity: Gravity,
}

/// Composable status bar.
pub struct StatusBar {
    items: Vec<ItemSlot>,
    modal: Option<usize>,
    pending_commands: Vec<(u16, Option<Box<dyn std::any::Any + Send>>)>,
}

impl StatusBar {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            modal: None,
            pending_commands: Vec::new(),
        }
    }

    /// Add an item with specified gravity.
    pub fn add(&mut self, item: impl StatusItemContent + 'static, gravity: Gravity) {
        self.items.push(ItemSlot {
            item: Box::new(item),
            gravity,
        });
    }

    /// Tick all items.
    pub fn tick(&mut self) {
        let tick = Event::Tick;
        for slot in &mut self.items {
            let _ = slot.item.handle_event(&tick);
        }
    }

    /// Drain pending commands (caller emits via ParentHandle).
    pub fn drain_commands(&mut self) -> Vec<(u16, Option<Box<dyn std::any::Any + Send>>)> {
        std::mem::take(&mut self.pending_commands)
    }

    fn collect_pending(&mut self) {
        for slot in &mut self.items {
            if let Some(mut pending) = slot.item.take_pending() {
                self.pending_commands.push((pending.command(), pending.take_data()));
            }
        }
    }

    fn draw_left(&mut self, buf: &mut dyn Drawable, w: u16, focused: bool) {
        let mut left_x: u16 = 0;
        for slot in &mut self.items {
            if slot.gravity != Gravity::Left {
                continue;
            }
            let item_w = slot.item.size_hint().preferred().w();
            if item_w == 0 {
                continue;
            }
            let avail = w.saturating_sub(left_x);
            if avail == 0 {
                break;
            }
            let sub_size = Size::new(item_w.min(avail), 1);
            slot.item.draw(
                &mut OffsetDrawable {
                    inner: buf,
                    offset_x: left_x,
                },
                sub_size,
                focused,
            );
            left_x = left_x.saturating_add(item_w).saturating_add(1);
        }
    }

    fn draw_right(&mut self, buf: &mut dyn Drawable, w: u16, focused: bool) {
        let mut right_x: u16 = w;
        for slot in self.items.iter_mut().rev() {
            if slot.gravity != Gravity::Right {
                continue;
            }
            let item_w = slot.item.size_hint().preferred().w();
            if item_w == 0 {
                continue;
            }
            if right_x < item_w.saturating_add(1) {
                break;
            }
            right_x = right_x.saturating_sub(item_w).saturating_sub(1);
            let sub_size = Size::new(item_w, 1);
            slot.item.draw(
                &mut OffsetDrawable {
                    inner: buf,
                    offset_x: right_x,
                },
                sub_size,
                focused,
            );
        }
    }

    fn dispatch_modal(&mut self, event: &Event) -> Option<HandleResult> {
        let idx = self.modal?;
        let slot = self.items.get_mut(idx)?;
        let result = slot.item.handle_event(event);
        if !slot.item.options().modal() {
            self.modal = None;
        }
        self.collect_pending();
        if result != HandleResult::Ignored {
            Some(result)
        } else {
            None
        }
    }

    fn dispatch_preprocess(&mut self, event: &Event) -> Option<HandleResult> {
        for i in 0..self.items.len() {
            if !self.items[i].item.options().preprocess() {
                continue;
            }
            let result = self.items[i].item.handle_event(event);
            if result != HandleResult::Ignored {
                if self.items[i].item.options().modal() {
                    self.modal = Some(i);
                }
                self.collect_pending();
                return Some(result);
            }
        }
        None
    }

    fn dispatch_normal(&mut self, event: &Event) -> Option<HandleResult> {
        for i in 0..self.items.len() {
            if self.items[i].item.options().preprocess() {
                continue;
            }
            let result = self.items[i].item.handle_event(event);
            if result != HandleResult::Ignored {
                if self.items[i].item.options().modal() {
                    self.modal = Some(i);
                }
                self.collect_pending();
                return Some(result);
            }
        }
        None
    }
}

impl Default for StatusBar {
    fn default() -> Self {
        Self::new()
    }
}

impl LeafContent for StatusBar {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, focused: bool) {
        let w = size.w();
        if w == 0 {
            return;
        }
        buf.set_style(StyleId::DEFAULT);
        buf.fill_rect(0, 0, w, 1, ' ');
        if let Some(idx) = self.modal {
            if let Some(slot) = self.items.get_mut(idx) {
                slot.item.draw(buf, Size::new(w, 1), focused);
            }
            return;
        }
        self.draw_left(buf, w, focused);
        self.draw_right(buf, w, focused);
    }

    fn handle_event(&mut self, event: &Event) -> HandleResult {
        if let Some(r) = self.dispatch_modal(event) {
            return r;
        }
        if let Some(r) = self.dispatch_preprocess(event) {
            return r;
        }
        if let Some(r) = self.dispatch_normal(event) {
            return r;
        }
        HandleResult::Ignored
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
        ViewOptions::new(false, true, false, false)
    }
}

/// Drawable wrapper that offsets all x coordinates.
struct OffsetDrawable<'a> {
    inner: &'a mut dyn Drawable,
    offset_x: u16,
}

impl Drawable for OffsetDrawable<'_> {
    fn set_style(&mut self, id: StyleId) {
        self.inner.set_style(id);
    }
    fn print(&mut self, pos: Point, text: &str) {
        self.inner.print(Point::new(pos.x() + self.offset_x, pos.y()), text);
    }
    fn put_char(&mut self, pos: Point, ch: char) {
        self.inner.put_char(Point::new(pos.x() + self.offset_x, pos.y()), ch);
    }
    fn put_glyph(&mut self, pos: Point, glyph_id: GlyphId) {
        self.inner
            .put_glyph(Point::new(pos.x() + self.offset_x, pos.y()), glyph_id);
    }
    fn fill_rect(&mut self, x: i16, y: i16, w: u16, h: u16, ch: char) {
        self.inner.fill_rect(x + self.offset_x as i16, y, w, h, ch);
    }
    fn hline(&mut self, y: i16, x_start: i16, x_end: i16, glyph_id: GlyphId) {
        let off = self.offset_x as i16;
        self.inner.hline(y, x_start + off, x_end + off, glyph_id);
    }
    fn vline(&mut self, x: i16, y_start: i16, y_end: i16, glyph_id: GlyphId) {
        self.inner.vline(x + self.offset_x as i16, y_start, y_end, glyph_id);
    }
    fn add_graphic(&mut self, x: u16, y: u16, w: u16, h: u16, fit: Fit, graphic: Graphic) {
        self.inner.add_graphic(x, y, w, h, fit, graphic);
    }
}
