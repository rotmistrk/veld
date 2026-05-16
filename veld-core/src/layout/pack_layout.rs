use crate::geometry::{Point, Size};
use crate::style::{GlyphId, StyleId};

use super::{Layout, LayoutResult, LineSegment, Orientation, PackSide, SizeHint, SlotGeometry};

/// Tk-style side-peeling layout.
pub struct PackLayout {
    sides: Vec<PackSide>,
    glyph_id: GlyphId,
    style_id: StyleId,
}

impl PackLayout {
    pub fn new(sides: Vec<PackSide>, glyph_id: GlyphId, style_id: StyleId) -> Self {
        Self {
            sides,
            glyph_id,
            style_id,
        }
    }

    pub fn sides(&self) -> &[PackSide] {
        &self.sides
    }
}

impl Layout for PackLayout {
    fn compute(&mut self, size: Size, hints: &[SizeHint]) -> LayoutResult {
        let n = hints.len().min(self.sides.len());
        let mut slots = Vec::with_capacity(n);
        let mut lines = Vec::new();

        // Remaining rect as (x, y, w, h)
        let mut rx: u16 = 0;
        let mut ry: u16 = 0;
        let mut rw: u16 = size.w();
        let mut rh: u16 = size.h();

        for (i, hint) in hints.iter().enumerate().take(n) {
            let pref = hint.preferred();
            let (origin, slot_size, line) = match self.sides[i] {
                PackSide::Left => {
                    let w = pref.w().min(rw);
                    let o = Point::new(rx, ry);
                    let s = Size::new(w, rh);
                    rx = rx.saturating_add(w);
                    rw = rw.saturating_sub(w);
                    let l = LineSegment::new(
                        Orientation::Vertical,
                        rx as i16,
                        ry as i16,
                        (ry + rh) as i16,
                        self.glyph_id,
                        self.style_id,
                    );
                    (o, s, Some(l))
                }
                PackSide::Right => {
                    let w = pref.w().min(rw);
                    let new_x = rx + rw - w;
                    let o = Point::new(new_x, ry);
                    let s = Size::new(w, rh);
                    rw = rw.saturating_sub(w);
                    let l = LineSegment::new(
                        Orientation::Vertical,
                        new_x as i16,
                        ry as i16,
                        (ry + rh) as i16,
                        self.glyph_id,
                        self.style_id,
                    );
                    (o, s, Some(l))
                }
                PackSide::Top => {
                    let h = pref.h().min(rh);
                    let o = Point::new(rx, ry);
                    let s = Size::new(rw, h);
                    ry = ry.saturating_add(h);
                    rh = rh.saturating_sub(h);
                    let l = LineSegment::new(
                        Orientation::Horizontal,
                        ry as i16,
                        rx as i16,
                        (rx + rw) as i16,
                        self.glyph_id,
                        self.style_id,
                    );
                    (o, s, Some(l))
                }
                PackSide::Bottom => {
                    let h = pref.h().min(rh);
                    let new_y = ry + rh - h;
                    let o = Point::new(rx, new_y);
                    let s = Size::new(rw, h);
                    rh = rh.saturating_sub(h);
                    let l = LineSegment::new(
                        Orientation::Horizontal,
                        new_y as i16,
                        rx as i16,
                        (rx + rw) as i16,
                        self.glyph_id,
                        self.style_id,
                    );
                    (o, s, Some(l))
                }
                PackSide::Fill => {
                    let o = Point::new(rx, ry);
                    let s = Size::new(rw, rh);
                    rw = 0;
                    rh = 0;
                    (o, s, None)
                }
            };
            slots.push(SlotGeometry::new(origin, slot_size));
            if let Some(l) = line {
                lines.push(l);
            }
        }

        LayoutResult::new(slots, lines)
    }
}
