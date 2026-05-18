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

    fn peel_left(&self, hint: &SizeHint, r: &mut PackRect) -> (Point, Size, Option<LineSegment>) {
        let w = hint.preferred().w().min(r.w);
        let o = Point::new(r.x, r.y);
        let s = Size::new(w, r.h);
        r.x = r.x.saturating_add(w);
        r.w = r.w.saturating_sub(w);
        let l = LineSegment::new(
            Orientation::Vertical,
            r.x as i16,
            r.y as i16,
            (r.y + r.h) as i16,
            self.glyph_id,
            self.style_id,
        );
        (o, s, Some(l))
    }

    fn peel_right(&self, hint: &SizeHint, r: &mut PackRect) -> (Point, Size, Option<LineSegment>) {
        let w = hint.preferred().w().min(r.w);
        let new_x = r.x + r.w - w;
        let o = Point::new(new_x, r.y);
        let s = Size::new(w, r.h);
        r.w = r.w.saturating_sub(w);
        let l = LineSegment::new(
            Orientation::Vertical,
            new_x as i16,
            r.y as i16,
            (r.y + r.h) as i16,
            self.glyph_id,
            self.style_id,
        );
        (o, s, Some(l))
    }

    fn peel_top(&self, hint: &SizeHint, r: &mut PackRect) -> (Point, Size, Option<LineSegment>) {
        let h = hint.preferred().h().min(r.h);
        let o = Point::new(r.x, r.y);
        let s = Size::new(r.w, h);
        r.y = r.y.saturating_add(h);
        r.h = r.h.saturating_sub(h);
        let l = LineSegment::new(
            Orientation::Horizontal,
            r.y as i16,
            r.x as i16,
            (r.x + r.w) as i16,
            self.glyph_id,
            self.style_id,
        );
        (o, s, Some(l))
    }

    fn peel_bottom(&self, hint: &SizeHint, r: &mut PackRect) -> (Point, Size, Option<LineSegment>) {
        let h = hint.preferred().h().min(r.h);
        let new_y = r.y + r.h - h;
        let o = Point::new(r.x, new_y);
        let s = Size::new(r.w, h);
        r.h = r.h.saturating_sub(h);
        let l = LineSegment::new(
            Orientation::Horizontal,
            new_y as i16,
            r.x as i16,
            (r.x + r.w) as i16,
            self.glyph_id,
            self.style_id,
        );
        (o, s, Some(l))
    }

    fn peel_fill(r: &mut PackRect) -> (Point, Size, Option<LineSegment>) {
        let o = Point::new(r.x, r.y);
        let s = Size::new(r.w, r.h);
        r.w = 0;
        r.h = 0;
        (o, s, None)
    }
}

/// Mutable remaining rectangle for peel operations.
struct PackRect {
    x: u16,
    y: u16,
    w: u16,
    h: u16,
}

impl Layout for PackLayout {
    fn compute(&mut self, size: Size, hints: &[SizeHint]) -> LayoutResult {
        let n = hints.len().min(self.sides.len());
        let mut slots = Vec::with_capacity(n);
        let mut lines = Vec::new();
        let mut r = PackRect {
            x: 0,
            y: 0,
            w: size.w(),
            h: size.h(),
        };

        for (i, hint) in hints.iter().enumerate().take(n) {
            let (origin, slot_size, line) = match self.sides[i] {
                PackSide::Left => self.peel_left(hint, &mut r),
                PackSide::Right => self.peel_right(hint, &mut r),
                PackSide::Top => self.peel_top(hint, &mut r),
                PackSide::Bottom => self.peel_bottom(hint, &mut r),
                PackSide::Fill => Self::peel_fill(&mut r),
            };
            slots.push(SlotGeometry::new(origin, slot_size));
            if let Some(l) = line {
                lines.push(l);
            }
        }

        LayoutResult::new(slots, lines)
    }
}
