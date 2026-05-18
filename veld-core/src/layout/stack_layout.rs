use crate::geometry::{Point, Size};
use crate::style::{GlyphId, StyleId};

use super::{Gravity, Layout, LayoutResult, LineSegment, Orientation, SizeHint, SlotGeometry};

/// Linear layout along one axis with weighted stretch distribution.
pub struct StackLayout {
    orientation: Orientation,
    gap: u16,
    glyph_id: GlyphId,
    style_id: StyleId,
    positions: Vec<i16>,
}

impl StackLayout {
    pub fn new(orientation: Orientation, gap: u16, glyph_id: GlyphId, style_id: StyleId) -> Self {
        Self {
            orientation,
            gap,
            glyph_id,
            style_id,
            positions: Vec::new(),
        }
    }

    pub fn orientation(&self) -> Orientation {
        self.orientation
    }

    pub fn gap(&self) -> u16 {
        self.gap
    }

    fn axis(&self, s: Size) -> u16 {
        match self.orientation {
            Orientation::Horizontal => s.w(),
            Orientation::Vertical => s.h(),
        }
    }

    fn cross(&self, s: Size) -> u16 {
        match self.orientation {
            Orientation::Horizontal => s.h(),
            Orientation::Vertical => s.w(),
        }
    }

    fn stretch_val(&self, h: &SizeHint) -> u16 {
        match self.orientation {
            Orientation::Horizontal => h.stretch().h(),
            Orientation::Vertical => h.stretch().v(),
        }
    }

    fn axis_max(&self, h: &SizeHint) -> Option<u16> {
        h.max().map(|m| self.axis(m))
    }

    fn apply_gravity(&self, axis_offset: u16, axis_size: u16, cross_total: u16, hint: &SizeHint) -> (Point, Size) {
        let g = hint.gravity();
        if g == Gravity::Fill {
            return match self.orientation {
                Orientation::Horizontal => (Point::new(axis_offset, 0), Size::new(axis_size, cross_total)),
                Orientation::Vertical => (Point::new(0, axis_offset), Size::new(cross_total, axis_size)),
            };
        }
        let pref_cross = self.cross(hint.preferred()).min(cross_total);
        let cross_offset = match g {
            Gravity::NW | Gravity::W | Gravity::SW => 0,
            Gravity::N | Gravity::Center | Gravity::S => cross_total.saturating_sub(pref_cross) / 2,
            Gravity::NE | Gravity::E | Gravity::SE => cross_total.saturating_sub(pref_cross),
            Gravity::Fill => 0,
        };
        match self.orientation {
            Orientation::Horizontal => (Point::new(axis_offset, cross_offset), Size::new(axis_size, pref_cross)),
            Orientation::Vertical => (Point::new(cross_offset, axis_offset), Size::new(pref_cross, axis_size)),
        }
    }

    fn compute_shrink_sizes(&self, mins: &[u16], total_min: u32, available: u16) -> Vec<u16> {
        let n = mins.len();
        if total_min == 0 {
            return vec![0; n];
        }
        let mut result = Vec::with_capacity(n);
        let mut remaining = available as u32;
        let mut remaining_min = total_min;
        for &m in mins {
            let alloc = if remaining_min > 0 {
                #[allow(clippy::cast_possible_truncation)]
                {
                    ((m as u32) * (available as u32) / total_min).min(remaining) as u16
                }
            } else {
                0
            };
            result.push(alloc);
            remaining = remaining.saturating_sub(alloc as u32);
            remaining_min = remaining_min.saturating_sub(m as u32);
        }
        result
    }

    fn distribute_stretch(&self, mins: &[u16], hints: &[SizeHint], surplus: u32) -> Vec<u16> {
        let n = mins.len();
        let total_stretch: u32 = hints.iter().map(|h| self.stretch_val(h) as u32).sum();
        let mut allocs = mins.to_vec();
        if total_stretch == 0 {
            return allocs;
        }
        let mut remaining_surplus = surplus;
        let mut remaining_stretch = total_stretch;
        for (i, h) in hints.iter().enumerate() {
            let sw = self.stretch_val(h) as u32;
            if sw == 0 {
                continue;
            }
            let share = (sw * remaining_surplus / remaining_stretch).min(remaining_surplus);
            let max_add = self
                .axis_max(h)
                .map(|mx| (mx as u32).saturating_sub(mins[i] as u32))
                .unwrap_or(u32::MAX);
            let add = share.min(max_add);
            #[allow(clippy::cast_possible_truncation)]
            let add_u16 = add as u16;
            allocs[i] = mins[i].saturating_add(add_u16);
            remaining_surplus = remaining_surplus.saturating_sub(add);
            remaining_stretch = remaining_stretch.saturating_sub(sw);
        }
        if remaining_surplus > 0 {
            for i in (0..n).rev() {
                if self.stretch_val(&hints[i]) > 0 && self.axis_max(&hints[i]).is_none() {
                    #[allow(clippy::cast_possible_truncation)]
                    let extra = remaining_surplus.min(u16::MAX as u32) as u16;
                    allocs[i] = allocs[i].saturating_add(extra);
                    break;
                }
            }
        }
        allocs
    }

    fn build_slots(&self, sizes: &[u16], hints: &[SizeHint], cross_size: u16) -> (Vec<SlotGeometry>, Vec<LineSegment>) {
        let n = sizes.len();
        let mut slots = Vec::with_capacity(n);
        let mut lines = Vec::new();
        let mut offset: u16 = 0;
        for (i, &child_size) in sizes.iter().enumerate() {
            let (origin, slot_size) = self.apply_gravity(offset, child_size, cross_size, &hints[i]);
            slots.push(SlotGeometry::new(origin, slot_size));
            offset = offset.saturating_add(child_size);
            if i < n - 1 && self.gap > 0 {
                let line_pos = offset as i16;
                let seg = match self.orientation {
                    Orientation::Horizontal => LineSegment::new(
                        Orientation::Vertical,
                        line_pos,
                        0,
                        cross_size as i16,
                        self.glyph_id,
                        self.style_id,
                    ),
                    Orientation::Vertical => LineSegment::new(
                        Orientation::Horizontal,
                        line_pos,
                        0,
                        cross_size as i16,
                        self.glyph_id,
                        self.style_id,
                    ),
                };
                lines.push(seg);
                offset = offset.saturating_add(self.gap);
            }
        }
        (slots, lines)
    }
}

impl Layout for StackLayout {
    fn compute(&mut self, size: Size, hints: &[SizeHint]) -> LayoutResult {
        let n = hints.len();
        if n == 0 {
            self.positions.clear();
            return LayoutResult::new(Vec::new(), Vec::new());
        }

        #[allow(clippy::cast_possible_truncation)]
        let total_gap = self
            .gap
            .saturating_mul(n.saturating_sub(1).min(u16::MAX as usize) as u16);
        let container = self.axis(size);
        let cross_size = self.cross(size);
        let available = container.saturating_sub(total_gap);

        let mins: Vec<u16> = hints.iter().map(|h| self.axis(h.min())).collect();
        let total_min: u32 = mins.iter().map(|&m| m as u32).sum();

        let sizes = if available as u32 <= total_min {
            self.compute_shrink_sizes(&mins, total_min, available)
        } else {
            let surplus = available as u32 - total_min;
            self.distribute_stretch(&mins, hints, surplus)
        };

        self.positions.clear();
        let mut offset: u16 = 0;
        for &child_size in &sizes {
            self.positions.push(offset as i16);
            offset = offset.saturating_add(child_size);
            offset = offset.saturating_add(self.gap);
        }

        let (slots, lines) = self.build_slots(&sizes, hints, cross_size);
        LayoutResult::new(slots, lines)
    }

    fn separator_at(&self, index: usize) -> Option<i16> {
        if index + 1 >= self.positions.len() {
            return None;
        }
        Some(self.positions[index + 1] - self.gap as i16)
    }

    fn move_separator(&mut self, _index: usize, _pos: i16) {
        // Separator movement adjusts basis — not implemented beyond trait default
    }
}
