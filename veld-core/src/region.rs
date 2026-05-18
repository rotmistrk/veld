//! Region — set of non-overlapping rectangles representing visible area.

use crate::geometry::{rect_subtract, Rect};

#[derive(Clone, Debug, Default)]
pub struct Region {
    rects: Vec<Rect>,
}

impl Region {
    pub fn new(rect: Rect) -> Self {
        if rect.is_empty() {
            Self::default()
        } else {
            Self { rects: vec![rect] }
        }
    }

    #[allow(dead_code)] // Used by compositing (not yet wired)
    pub(crate) fn subtract(&mut self, occluder: Rect) {
        let mut result = Vec::new();
        for r in &self.rects {
            result.extend(rect_subtract(*r, occluder));
        }
        self.rects = result;
    }

    #[allow(dead_code)] // Used by compositing (not yet wired)
    pub(crate) fn clip(&mut self, boundary: Rect) {
        self.rects.retain_mut(|r| {
            if let Some(clipped) = r.intersect(boundary) {
                *r = clipped;
                true
            } else {
                false
            }
        });
    }

    pub fn is_empty(&self) -> bool {
        self.rects.is_empty()
    }

    pub fn rects(&self) -> &[Rect] {
        &self.rects
    }
}
